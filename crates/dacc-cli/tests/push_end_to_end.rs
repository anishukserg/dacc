//! Сквозной сценарий решения 83 (работа w-push-check): настоящий `git push` в
//! локальный bare-репозиторий (путь на диске, не сеть) через `.githooks/pre-push`
//! на sh и git. Без `cargo dacc push-check` push отказан хуком, после него —
//! проходит. PATH ребёнка — только системные каталоги: ни cargo, ни инструмента.

mod common;
mod push_support;

use common::TempRepo;
use push_support::commit;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const HOOK: &str = include_str!("../../../.githooks/pre-push");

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
