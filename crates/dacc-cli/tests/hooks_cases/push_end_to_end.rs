//! Сквозной сценарий решения 83 (работа w-push-check): настоящий `git push` в
//! локальный bare-репозиторий (путь на диске, не сеть) через `.githooks/pre-push`
//! на sh и git. Без `cargo dacc push-check` push отказан хуком, после него —
//! проходит. PATH ребёнка — только системные каталоги: ни cargo, ни инструмента.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 3 места на 2026-12-15")]

use crate::common;
use crate::push_support;

use common::TempRepo;
use push_support::commit;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const HOOK: &str = include_str!("../../../../.githooks/pre-push");

fn bare_tip(repo: &TempRepo, bare: &str) -> String {
    repo.git(&["--git-dir", bare, "rev-parse", "refs/heads/master"])
        .trim()
        .to_owned()
}

#[test]
fn a_push_is_refused_by_the_hook_until_push_check_has_passed() {
    let repo = TempRepo::new("push-e2e");
    repo.write(
        "Cargo.toml",
        &format!("[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"{VERSION}\"\n"),
    );
    repo.write("deny.toml", "[advisories]\n");
    repo.executable(".githooks/pre-push", HOOK);
    repo.git(&["config", "core.hooksPath", ".githooks"]);
    let bare = repo.beside("origin.git");
    let bare = bare.to_string_lossy().into_owned();
    repo.git(&["init", "-q", "--bare", &bare]);
    repo.git(&["remote", "add", "origin", &bare]);
    repo.write("a.txt", "a\n");
    commit(&repo, "первый");
    repo.write("b.txt", "b\n");
    let tip = commit(&repo, "второй");

    let refused = repo.system_program("git", &["push", "origin", "master"], "");
    assert_ne!(refused.code, 0, "{}", refused.output());
    assert!(
        refused.stderr.contains("cargo dacc push-check"),
        "{}",
        refused.output()
    );
    assert_ne!(
        repo.git_code(&["--git-dir", &bare, "rev-parse", "refs/heads/master"]),
        0
    );

    let checked = repo.tool(&["push-check", "origin"]);
    assert_eq!(checked.code, 0, "{}", checked.output());

    let pushed = repo.system_program("git", &["push", "origin", "master"], "");
    assert_eq!(pushed.code, 0, "{}", pushed.output());
    assert_eq!(bare_tip(&repo, &bare), tip);

    // Следующий коммит снова без вердикта: хук отказывает только на нём.
    repo.write("c.txt", "c\n");
    let next = commit(&repo, "третий");
    let refused = repo.system_program("git", &["push", "origin", "master"], "");
    assert_ne!(refused.code, 0, "{}", refused.output());
    assert!(
        refused.stderr.contains("1 commit(s)"),
        "{}",
        refused.output()
    );
    assert_eq!(bare_tip(&repo, &bare), tip);

    assert_eq!(repo.tool(&["push-check"]).code, 0);
    let pushed = repo.system_program("git", &["push", "origin", "master"], "");
    assert_eq!(pushed.code, 0, "{}", pushed.output());
    assert_eq!(bare_tip(&repo, &bare), next);

    // Тот же push на другую версию инструмента не пройдёт: вердикт другой версии.
    repo.write("d.txt", "d\n");
    commit(&repo, "четвёртый");
    repo.set_tool_version("0.0.1");
    assert_eq!(repo.tool(&["push-check"]).code, 0);
    let refused = repo.system_program("git", &["push", "origin", "master"], "");
    assert_ne!(refused.code, 0, "{}", refused.output());
}

/// Настоящий push старшего коммита и push по адресу: вершина без вердикта
/// вершины отказана и называет `--tip`, адрес настроенного удалённого судится
/// как оно, чужой адрес отказан хуком одной строкой.
#[test]
fn an_older_tip_and_an_address_go_through_the_same_check() {
    let repo = TempRepo::new("push-e2e-tip");
    repo.write(
        "Cargo.toml",
        &format!("[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"{VERSION}\"\n"),
    );
    repo.write("deny.toml", "[advisories]\n");
    repo.executable(".githooks/pre-push", HOOK);
    repo.git(&["config", "core.hooksPath", ".githooks"]);
    let bare = repo.beside("origin.git").to_string_lossy().into_owned();
    let stranger = repo.beside("stranger.git").to_string_lossy().into_owned();
    for path in [&bare, &stranger] {
        repo.git(&["init", "-q", "--bare", path]);
    }
    repo.git(&["remote", "add", "origin", &bare]);
    repo.write("a.txt", "a\n");
    let first = commit(&repo, "первый");
    repo.write("b.txt", "b\n");
    commit(&repo, "второй");
    assert_eq!(repo.tool(&["push-check", "origin"]).code, 0);

    let refused = repo.system_program("git", &["push", "origin", "HEAD~1:refs/heads/master"], "");
    assert_ne!(refused.code, 0, "{}", refused.output());
    assert!(
        refused
            .stderr
            .contains(&format!("push-check origin --tip {first}")),
        "{}",
        refused.output()
    );
    assert_eq!(
        repo.tool(&["push-check", "origin", "--tip", "HEAD~1"]).code,
        0
    );
    let pushed = repo.system_program("git", &["push", "origin", "HEAD~1:refs/heads/master"], "");
    assert_eq!(pushed.code, 0, "{}", pushed.output());
    assert_eq!(bare_tip(&repo, &bare), first);

    // По адресу настроенного удалённого: как по имени.
    let by_address = repo.system_program("git", &["push", &bare, "master"], "");
    assert_eq!(by_address.code, 0, "{}", by_address.output());
    // По чужому адресу: хук отказывает до всякой работы.
    let foreign = repo.system_program("git", &["push", &stranger, "master"], "");
    assert_ne!(foreign.code, 0, "{}", foreign.output());
    assert!(
        foreign
            .stderr
            .contains("push to a configured remote by name or URL"),
        "{}",
        foreign.output()
    );
}

/// Настоящий push тега: аннотированный без `push-check --tip <тег>` отказан
/// хуком и называет тег, после него уходит; лёгкий уходит так же.
#[test]
fn an_annotated_tag_goes_after_push_check_of_the_tag() {
    let repo = TempRepo::new("push-e2e-tag");
    repo.write(
        "Cargo.toml",
        &format!("[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"{VERSION}\"\n"),
    );
    repo.write("deny.toml", "[advisories]\n");
    repo.executable(".githooks/pre-push", HOOK);
    repo.git(&["config", "core.hooksPath", ".githooks"]);
    let bare = repo.beside("origin.git").to_string_lossy().into_owned();
    repo.git(&["init", "-q", "--bare", &bare]);
    repo.git(&["remote", "add", "origin", &bare]);
    repo.write("a.txt", "a\n");
    let tip = commit(&repo, "первый");
    repo.git(&["tag", "-a", "-m", "выпуск", "v1"]);
    repo.git(&["tag", "light"]);
    let tag_ref = |name: &str| format!("refs/tags/{name}");
    let remote_has = |name: &str| {
        repo.git_code(&[
            "--git-dir",
            &bare,
            "rev-parse",
            "--verify",
            "-q",
            &tag_ref(name),
        ]) == 0
    };

    let refused = repo.system_program("git", &["push", "origin", "v1"], "");
    assert_ne!(refused.code, 0, "{}", refused.output());
    assert!(
        refused
            .stderr
            .contains("push-check origin --tip refs/tags/v1"),
        "{}",
        refused.output()
    );
    assert!(!remote_has("v1"));

    let checked = repo.tool(&["push-check", "origin", "--tip", "v1"]);
    assert_eq!(checked.code, 0, "{}", checked.output());
    let pushed = repo.system_program("git", &["push", "origin", "v1"], "");
    assert_eq!(pushed.code, 0, "{}", pushed.output());
    let object = repo.git(&["--git-dir", &bare, "rev-parse", &tag_ref("v1")]);
    assert_eq!(object.trim(), repo.git(&["rev-parse", "v1"]).trim());
    assert_ne!(object.trim(), tip);

    let light = repo.system_program("git", &["push", "origin", "light"], "");
    assert_eq!(light.code, 0, "{}", light.output());
    assert!(remote_has("light"));
}
