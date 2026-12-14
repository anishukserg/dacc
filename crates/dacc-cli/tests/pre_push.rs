//! Хук pre-push по решению 83 (работа w-push-check): быстрый, без cargo-deny,
//! перепроверки журнала, поиска имён и сети. Он отказывает на ветках архива и на
//! коммитах без вердикта `cargo dacc push-check` текущей версии. Хук существует
//! в двух видах — подкоманда `hook pre-push` и `.githooks/pre-push` на sh и git
//! без cargo; сценарии идут через оба. Тяжёлые проверки — в `push_check.rs`.

mod common;
mod push_support;

use common::{Run, TempRepo};
use push_support::ZERO;

/// Версия инструмента тестов — она же в корневом Cargo.toml временного дерева.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Нулевой идентификатор в репозитории SHA-256: git шлёт 64 нуля.
const ZERO_SHA256: &str = "0000000000000000000000000000000000000000000000000000000000000000";

const HOOK: &str = include_str!("../../../.githooks/pre-push");

/// Репозиторий с хуком `.githooks/pre-push`, версией в корневом Cargo.toml и двумя
/// коммитами. Возвращает репозиторий и хэши коммитов.
fn hook_repo(name: &str) -> (TempRepo, String, String) {
    let repo = TempRepo::new(name);
    repo.write(
        "Cargo.toml",
        &format!("[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"{VERSION}\"\nedition = \"2021\"\n"),
    );
    repo.executable(".githooks/pre-push", HOOK);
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

/// Вердикты `version` для `shas` в файле хука; пишет подставку теста, а не
/// инструмент: сквозной сценарий пользуется настоящим `push-check`.
fn verdicts(repo: &TempRepo, version: &str, shas: &[&str]) {
    let text: String = shas
        .iter()
        .map(|sha| format!("{sha} {version}\n"))
        .collect();
    std::fs::write(repo.path(".git/dacc-push-verdicts"), text).expect("вердикты записаны");
}

fn lines(refs: &[(&str, &str, &str)]) -> String {
    refs.iter()
        .map(|(reference, local, remote)| format!("{reference} {local} {reference} {remote}\n"))
        .collect()
}

/// Хук в обоих видах: имя вида и ответ на один и тот же ввод.
fn both(repo: &TempRepo, refs: &[(&str, &str, &str)]) -> [(&'static str, Run); 2] {
    let input = lines(refs);
    [
        (
            "rust",
            repo.tool_with_input(&["hook", "pre-push", "origin", "url"], &input),
        ),
        (
            "sh",
            repo.system_program("sh", &[".githooks/pre-push", "origin", "url"], &input),
        ),
    ]
}

#[test]
fn commits_with_verdicts_of_the_current_version_go() {
    let (repo, first, second) = hook_repo("pre-push-verdicts");
    verdicts(&repo, VERSION, &[&first, &second]);
    for (kind, run) in both(&repo, &[("refs/heads/master", &second, ZERO)]) {
        assert_eq!(run.code, 0, "{kind}: {}", run.output());
        assert_eq!(run.stderr, "", "{kind}");
    }
}

#[test]
fn a_commit_without_a_verdict_is_refused_in_one_line_naming_the_command() {
    let (repo, first, second) = hook_repo("pre-push-no-verdict");
    // Нет файла вердиктов вовсе.
    for (kind, run) in both(&repo, &[("refs/heads/master", &second, ZERO)]) {
        assert_eq!(run.code, 1, "{kind}: {}", run.output());
        assert_eq!(run.stderr.lines().count(), 1, "{kind}: {}", run.output());
        assert!(
            run.stderr.contains("cargo dacc push-check") && run.stderr.contains("2 commit(s)"),
            "{kind}: {}",
            run.output()
        );
    }
    // Вердикт только у одного из двух.
    verdicts(&repo, VERSION, &[&first]);
    for (kind, run) in both(&repo, &[("refs/heads/master", &second, ZERO)]) {
        assert_eq!(run.code, 1, "{kind}: {}", run.output());
        assert!(
            run.stderr.contains("1 commit(s)"),
            "{kind}: {}",
            run.output()
        );
    }
}

#[test]
fn a_verdict_of_another_version_does_not_count() {
    let (repo, first, second) = hook_repo("pre-push-other-version");
    verdicts(&repo, "0.0.1", &[&first, &second]);
    for (kind, run) in both(&repo, &[("refs/heads/master", &second, ZERO)]) {
        assert_eq!(run.code, 1, "{kind}: {}", run.output());
        assert!(
            run.stderr.contains("cargo dacc push-check"),
            "{kind}: {}",
            run.output()
        );
    }
    // Версия записи — всё слово: префикс версии вердиктом не служит.
    verdicts(&repo, &format!("{VERSION}0"), &[&first, &second]);
    for (kind, run) in both(&repo, &[("refs/heads/master", &second, ZERO)]) {
        assert_eq!(run.code, 1, "{kind}: {}", run.output());
    }
}

#[test]
fn the_commits_the_remote_has_need_no_verdict() {
    let (repo, first, second) = hook_repo("pre-push-known-tip");
    verdicts(&repo, VERSION, &[&second]);
    for (kind, run) in both(&repo, &[("refs/heads/master", &second, &first)]) {
        assert_eq!(run.code, 0, "{kind}: {}", run.output());
    }
    // Удалённая вершина неизвестна: судится всё, чего нет в ветках удалённого.
    let unknown = "1111111111111111111111111111111111111111";
    for (kind, run) in both(&repo, &[("refs/heads/master", &second, unknown)]) {
        assert_eq!(run.code, 1, "{kind}: {}", run.output());
        assert!(
            run.stderr.contains("1 commit(s)"),
            "{kind}: {}",
            run.output()
        );
    }
    repo.git(&["remote", "add", "origin", "/nonexistent/origin.git"]);
    repo.git(&["update-ref", "refs/remotes/origin/master", &first]);
    for (kind, run) in both(&repo, &[("refs/heads/master", &second, unknown)]) {
        assert_eq!(run.code, 0, "{kind}: {}", run.output());
    }
}

#[test]
fn archive_branch_is_not_published_even_with_verdicts() {
    let (repo, first, second) = hook_repo("pre-push-archive");
    verdicts(&repo, VERSION, &[&first, &second]);
    for (kind, run) in both(&repo, &[("refs/heads/archive/old", &second, ZERO)]) {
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
    for (kind, run) in both(&repo, &refs) {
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
        for (kind, run) in both(&repo, &[("refs/heads/gone", zero, &second)]) {
            assert_eq!(run.code, 0, "{kind}: {}", run.output());
            assert_eq!(run.stderr, "", "{kind}");
        }
    }
}

#[test]
fn the_sh_hook_reads_the_version_of_the_root_manifest() {
    let (repo, first, second) = hook_repo("pre-push-manifest-version");
    verdicts(&repo, "7.7.7", &[&first, &second]);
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
