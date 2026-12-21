//! Хук pre-push по решению 83 (работа w-push-check): быстрый, без cargo-deny,
//! перепроверки журнала, поиска имён и сети. Он отказывает на ветках архива и на
//! коммитах без вердикта `cargo dacc push-check` текущей версии. Хук существует
//! в двух видах — подкоманда `hook pre-push` и `.githooks/pre-push` на sh и git
//! без cargo; сценарии идут через оба. Тяжёлые проверки — в `push_check.rs`,
//! диапазоны, адреса, вершины и список имён — в `pre_push_ranges.rs`.
#![expect(
    clippy::format_push_string,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;
use crate::push_support;

use common::TempRepo;
use push_support::{both, install_hook, lines, seed_verdicts, ZERO};

/// Версия инструмента тестов — она же в корневом Cargo.toml временного дерева.
const VERSION: &str = push_support::TOOL_VERSION;

/// Нулевой идентификатор в репозитории SHA-256: git шлёт 64 нуля.
const ZERO_SHA256: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// Репозиторий с хуком `.githooks/pre-push`, версией в корневом Cargo.toml,
/// удалённым `origin` и двумя коммитами. Возвращает репозиторий и хэши коммитов.
fn hook_repo(name: &str) -> (TempRepo, String, String) {
    let repo = TempRepo::new(name);
    install_hook(&repo, VERSION);
    repo.git(&["remote", "add", "origin", "/nonexistent/origin.git"]);
    repo.write("a.txt", "a\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "первый"]);
    let first = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    repo.write("b.txt", "b\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "второй"]);
    let second = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    (repo, first, second)
}

fn push(repo: &TempRepo, refs: &[(&str, &str, &str)]) -> [(&'static str, common::Run); 2] {
    both(repo, "origin", "url", refs)
}

#[test]
fn commits_with_verdicts_of_the_current_version_go() {
    let (repo, first, second) = hook_repo("pre-push-verdicts");
    seed_verdicts(&repo, VERSION, &[&first, &second], &[&second]);
    for (kind, run) in push(&repo, &[("refs/heads/master", &second, ZERO)]) {
        assert_eq!(run.code, 0, "{kind}: {}", run.output());
        assert_eq!(run.stderr, "", "{kind}");
    }
}

#[test]
fn a_commit_without_a_verdict_is_refused_in_one_line_naming_the_full_command() {
    let (repo, first, second) = hook_repo("pre-push-no-verdict");
    // Нет файла вердиктов вовсе.
    for (kind, run) in push(&repo, &[("refs/heads/master", &second, ZERO)]) {
        assert_eq!(run.code, 1, "{kind}: {}", run.output());
        assert_eq!(run.stderr.lines().count(), 1, "{kind}: {}", run.output());
        assert!(
            run.stderr.contains("2 commit(s)")
                && run
                    .stderr
                    .contains("cargo dacc push-check origin --tip refs/heads/master"),
            "{kind}: {}",
            run.output()
        );
    }
    // Вердикт только у одного из двух.
    seed_verdicts(&repo, VERSION, &[&first], &[&second]);
    for (kind, run) in push(&repo, &[("refs/heads/master", &second, ZERO)]) {
        assert_eq!(run.code, 1, "{kind}: {}", run.output());
        assert!(
            run.stderr.contains("1 commit(s)"),
            "{kind}: {}",
            run.output()
        );
    }
    // Ссылка не называет ветку (`HEAD~1:master`): подсказка называет sha.
    for (kind, run) in push(&repo, &[("HEAD", &second, ZERO)]) {
        assert!(
            run.stderr.contains(&format!("--tip {second}")),
            "{kind}: {}",
            run.output()
        );
    }
}

/// Версия записи — всё слово: ни префикс версии инструмента, ни продолжение его
/// версии, ни хвост sha вердиктом не служат. Мутант хука без `-x` у grep
/// засчитывает строку `<sha> 1.1` при версии 1.1.0 (строка файла — подстрока
/// искомой), и первый случай его краснит.
#[test]
fn a_verdict_of_another_version_does_not_count() {
    let (repo, first, second) = hook_repo("pre-push-other-version");
    let prefix = VERSION.rsplit_once('.').expect("версия из точек").0;
    let longer = format!("{VERSION}0");
    let cases = [
        ("другая версия", "0.0.1", first.clone(), second.clone()),
        ("префикс версии", prefix, first.clone(), second.clone()),
        (
            "продолжение версии",
            longer.as_str(),
            first.clone(),
            second.clone(),
        ),
        (
            "хвост sha",
            VERSION,
            first[35..].to_owned(),
            second[35..].to_owned(),
        ),
    ];
    for (what, version, one, two) in &cases {
        // Вердикты коммитов даны как в случае, а вердикт вершины верен.
        seed_verdicts(&repo, version, &[one, two], &[]);
        let mut text = std::fs::read_to_string(repo.path(".git/dacc-push-verdicts")).expect("файл");
        text.push_str(&format!("{second} {VERSION} tip\n"));
        std::fs::write(repo.path(".git/dacc-push-verdicts"), text).expect("вершина");
        for (kind, run) in push(&repo, &[("refs/heads/master", &second, ZERO)]) {
            assert_eq!(run.code, 1, "{what}, {kind}: {}", run.output());
            assert!(
                run.stderr.contains("2 commit(s)"),
                "{what}, {kind}: {}",
                run.output()
            );
        }
    }
}

#[test]
fn the_commits_the_remote_has_need_no_verdict() {
    let (repo, first, second) = hook_repo("pre-push-known-tip");
    seed_verdicts(&repo, VERSION, &[&second], &[&second]);
    for (kind, run) in push(&repo, &[("refs/heads/master", &second, &first)]) {
        assert_eq!(run.code, 0, "{kind}: {}", run.output());
    }
    // Удалённая вершина неизвестна: судится всё, чего нет в ветках удалённого.
    let unknown = "1111111111111111111111111111111111111111";
    for (kind, run) in push(&repo, &[("refs/heads/master", &second, unknown)]) {
        assert_eq!(run.code, 1, "{kind}: {}", run.output());
        assert!(
            run.stderr.contains("1 commit(s)"),
            "{kind}: {}",
            run.output()
        );
    }
    repo.git(&["update-ref", "refs/remotes/origin/master", &first]);
    for (kind, run) in push(&repo, &[("refs/heads/master", &second, unknown)]) {
        assert_eq!(run.code, 0, "{kind}: {}", run.output());
    }
}

#[test]
fn archive_branch_is_not_published_even_with_verdicts() {
    let (repo, first, second) = hook_repo("pre-push-archive");
    seed_verdicts(&repo, VERSION, &[&first, &second], &[&second]);
    for (kind, run) in push(&repo, &[("refs/heads/archive/old", &second, ZERO)]) {
        assert_eq!(run.code, 1, "{kind}: {}", run.output());
        assert!(
            run.stderr.contains("archive branch"),
            "{kind}: {}",
            run.output()
        );
    }
    // Каждая ссылка ввода судится: вторая — архив.
    let refs = [
        ("refs/heads/master", second.as_str(), ZERO),
        ("refs/heads/archive/old", second.as_str(), ZERO),
    ];
    for (kind, run) in push(&repo, &refs) {
        assert_eq!(run.code, 1, "{kind}: {}", run.output());
        assert!(
            run.stderr.contains("archive branch refs/heads/archive/old"),
            "{kind}: {}",
            run.output()
        );
    }
}

#[test]
fn deleting_a_reference_needs_no_verdict() {
    // Удаление ссылки: локальный id нулевой; в SHA-256 это 64 нуля.
    let (repo, _, second) = hook_repo("pre-push-delete");
    for zero in [ZERO, ZERO_SHA256] {
        for (kind, run) in push(&repo, &[("refs/heads/gone", zero, &second)]) {
            assert_eq!(run.code, 0, "{kind}: {}", run.output());
            assert_eq!(run.stderr, "", "{kind}");
        }
    }
}

#[test]
fn the_sh_hook_reads_the_version_of_the_root_manifest() {
    let (repo, first, second) = hook_repo("pre-push-manifest-version");
    seed_verdicts(&repo, "7.7.7", &[&first, &second], &[&second]);
    repo.write(
        "Cargo.toml",
        "[package]\nversion = \"1.0.0\"\n\n[workspace.package]\nversion = \"7.7.7\"\n\n[other]\nversion = \"3.0.0\"\n",
    );
    let input = lines(&[("refs/heads/master", &second, ZERO)]);
    let run = repo.system_program("sh", &[".githooks/pre-push", "origin", "url"], &input);
    assert_eq!(run.code, 0, "{}", run.output());
    repo.write("Cargo.toml", "[package]\nversion = \"7.7.7\"\n");
    let run = repo.system_program("sh", &[".githooks/pre-push", "origin", "url"], &input);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(run.stderr.contains("workspace.package"), "{}", run.output());
}
