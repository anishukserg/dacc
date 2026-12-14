//! `cargo dacc push-check` (решение 83, работа w-push-check): проверка до push
//! по диапазону от удалённой ветки до вершины — сообщения коммитов, приземления
//! журнала, внешние имена в истории, cargo-deny на вершине — и вердикты по sha и
//! версии инструмента в `.git/dacc-push-verdicts`. Хук pre-push их только читает
//! (`pre_push.rs`, `push_end_to_end.rs`). Сети в сценариях нет: удалённый
//! репозиторий — имя без адреса, cargo-deny — подставной.

mod common;
mod done_support;
mod independence_support;
mod push_support;
mod recheck_support;
mod work_support;

use common::{tools, Run, TempRepo};
use push_support::{commit, forget_remote, remote_at, ZERO};
use recheck_support::{events, forge, profile, tree_of};
use std::fs;
use work_support::{planned_repo, with_parent};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn verdict_lines(repo: &TempRepo) -> Vec<String> {
    fs::read_to_string(repo.path(".git/dacc-push-verdicts"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

fn head(repo: &TempRepo) -> String {
    repo.git(&["rev-parse", "HEAD"]).trim().to_owned()
}

fn first_line(run: &Run) -> &str {
    run.stdout.lines().next().unwrap_or("")
}

/// Репозиторий со списком внешних имён, чистой базой и коммитом со следом имени.
fn history_with_leak(name: &str) -> (TempRepo, String, String) {
    let repo = TempRepo::new(name);
    repo.write("clean.txt", "чисто\n");
    let clean = commit(&repo, "база");
    fs::write(repo.path(".git/info/dacc-external-names"), "zzvneshniy\n").expect("список");
    repo.write("leak.txt", "след ZZVneshniy\n");
    let leak = commit(&repo, "след");
    (repo, clean, leak)
}

#[test]
fn a_clean_range_gets_a_verdict_per_sha_and_version() {
    let repo = TempRepo::new("pc-clean");
    repo.write("a.txt", "a\n");
    let first = commit(&repo, "первый");
    repo.write("b.txt", "b\n");
    let second = commit(&repo, "второй");
    remote_at(&repo, ZERO);
    let run = repo.tool(&["push-check", "origin"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        first_line(&run),
        format!("PUSH-CHECK OK: 2 commit(s) checked, verdicts of version {VERSION} recorded"),
        "{}",
        run.output()
    );
    assert_eq!(
        verdict_lines(&repo),
        [format!("{first} {VERSION}"), format!("{second} {VERSION}")]
    );
    let leftovers: Vec<_> = fs::read_dir(repo.path(".git"))
        .expect("каталог git")
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"))
        .collect();
    assert!(
        leftovers.is_empty(),
        "временный файл остался: {leftovers:?}"
    );
}

#[test]
fn a_commit_without_a_basis_is_refused_and_no_verdict_is_written() {
    let repo = TempRepo::new("pc-no-basis");
    repo.write("a.txt", "a\n");
    commit(&repo, "первый");
    repo.write("b.txt", "b\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[FEAT](cli): без основания"]);
    let bad = head(&repo);
    remote_at(&repo, ZERO);
    let run = repo.tool(&["push-check", "origin"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        first_line(&run).starts_with("PUSH-CHECK REFUSED"),
        "{}",
        run.output()
    );
    assert!(run.stderr.contains(&bad[..12]), "{}", run.output());
    assert!(
        run.stderr.contains("[basis-trailer-missing]"),
        "{}",
        run.output()
    );
    assert!(
        verdict_lines(&repo).is_empty(),
        "вердикты записаны при отказе"
    );
}

/// Репозиторий с коммитом работы w-002 и коммитом журнала, дописавшим
/// приземление этой работы руками мимо хуков. Крейта нет: шаг зависимостей
/// назван невыполненным. `pin` — версия dacc-work в Cargo.lock дерева.
/// Возвращает репозиторий, опору диапазона и вершину.
fn forged_landing(name: &str, executor: &str, pin: Option<&str>) -> (TempRepo, String, String) {
    let repo = planned_repo(name);
    repo.write(
        "doc/admission/a-nolanding.rs",
        &profile("a-nolanding", false, false),
    );
    // Профиль входит в корневой коммит: выдача после корня должна быть
    // приземлена, а в корне права — начало истории.
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--amend", "--no-edit", "--no-verify"]);
    with_parent(&repo);
    let base = head(&repo);
    repo.write("feature.txt", "значение\n");
    if let Some(version) = pin {
        repo.write(
            "Cargo.lock",
            &format!("version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"{version}\"\n"),
        );
    }
    repo.commit_work("[FEAT](cli): значение", "w-002");
    let commit = head(&repo);
    let tree = tree_of(&repo, "HEAD");
    forge(
        &repo,
        &events("w-002", executor, &commit, &tree, Some(executor)),
    );
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[PLAN](cli): журнал",
        "-m",
        "Dacc-Work: w-001",
    ]);
    let tip = head(&repo);
    (repo, base, tip)
}

/// Приземление, дописанное в журнал руками и закоммиченное через
/// `--no-verify`, не получает вердикта: push-check судит журнал коммитов диапазона
/// калиткой. Профиль с правом приземления проходит.
#[test]
fn a_hand_appended_landing_in_the_range_is_refused() {
    let (repo, base, tip) = forged_landing("pc-forged-landing", "a-nolanding", None);
    let run = push_support::check(&repo, &tip, &base);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stderr.contains("journal landing recheck") && run.stderr.contains("[landing-denied]"),
        "{}",
        run.output()
    );
    assert!(
        first_line(&run).starts_with("PUSH-CHECK REFUSED"),
        "{}",
        run.output()
    );
    assert!(verdict_lines(&repo).is_empty());

    // Новая ссылка: диапазон — все коммиты, которых нет ни в одной удалённой ветке.
    forget_remote(&repo);
    let run = push_support::check(&repo, &tip, ZERO);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stderr.contains("[landing-denied]"), "{}", run.output());

    let (repo, base, tip) = forged_landing("pc-honest-landing", "a-maintainer", None);
    let run = push_support::check(&repo, &tip, &base);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(verdict_lines(&repo).contains(&format!("{tip} {VERSION}")));
}

/// Приземление, сделанное до правила, не судится: коммит журнала, закрепляющий
/// dacc-work ниже версии правила, правилом не охвачен; закрепляющий версию ввода
/// правила (1.0.0, `version::JOURNAL_RANGE_SINCE`) — судится.
#[test]
fn a_landing_made_before_the_rule_is_not_judged() {
    let (repo, base, tip) = forged_landing("pc-pre-rule", "a-nolanding", Some("0.6.0"));
    let run = push_support::check(&repo, &tip, &base);
    assert_eq!(run.code, 0, "{}", run.output());

    let (repo, base, tip) = forged_landing("pc-at-rule", "a-nolanding", Some("1.0.0"));
    let run = push_support::check(&repo, &tip, &base);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stderr.contains("[landing-denied]"), "{}", run.output());
}

#[test]
fn an_external_name_in_the_history_is_refused() {
    let (repo, clean, leak) = history_with_leak("pc-leak");
    let run = push_support::check(&repo, &leak, ZERO);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        first_line(&run).starts_with("PUSH-CHECK REFUSED"),
        "{}",
        run.output()
    );
    assert!(
        run.stderr.contains("contains an external name") && run.stderr.contains("  file: leak.txt"),
        "{}",
        run.output()
    );
    assert!(verdict_lines(&repo).is_empty());
    // Вершина до следа чиста.
    let run = push_support::check(&repo, &clean, ZERO);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Репозиторий, где вершина несёт Cargo.toml и deny.toml: шаг cargo-deny идёт.
fn deny_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("Cargo.toml", "[workspace]\nmembers = []\n");
    repo.write("deny.toml", "[advisories]\n");
    repo.write("a.txt", "a\n");
    commit(&repo, "первый");
    remote_at(&repo, ZERO);
    repo
}

fn fake_deny_path(repo: &TempRepo) -> std::path::PathBuf {
    repo.beside(tools::FAKE_TOOLS_DIR).join("cargo-deny")
}

fn deny_argv(repo: &TempRepo) -> std::path::PathBuf {
    repo.beside(tools::FAKE_TOOLS_DIR).join(tools::DENY_ARGV)
}

#[test]
fn a_refusal_of_cargo_deny_on_the_tip_is_a_refusal() {
    let repo = deny_repo("pc-deny-refused");
    fs::write(
        fake_deny_path(&repo),
        "#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'cargo-deny 0.0.0'; exit 0; fi\n\
         echo 'error[vulnerability]: RUSTSEC-0000-0000 in a-crate' >&2\nexit 1\n",
    )
    .expect("подставной cargo-deny");
    let run = repo.tool(&["push-check", "origin"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        first_line(&run).starts_with("PUSH-CHECK REFUSED"),
        "{}",
        run.output()
    );
    assert!(run.stderr.contains("RUSTSEC-0000-0000"), "{}", run.output());
    assert!(
        run.stderr.contains("did not pass cargo-deny"),
        "{}",
        run.output()
    );
    assert!(verdict_lines(&repo).is_empty());
}

#[test]
fn a_repeated_run_checks_only_commits_without_a_verdict() {
    let repo = deny_repo("pc-repeat");
    let run = repo.tool(&["push-check", "origin"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(deny_argv(&repo).exists(), "cargo-deny на вершине не вызван");
    fs::remove_file(deny_argv(&repo)).expect("след вызова убран");

    // Ничего нового: ни проверок, ни cargo-deny.
    let run = repo.tool(&["push-check", "origin"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        first_line(&run).contains("all have verdicts"),
        "{}",
        run.output()
    );
    assert!(!deny_argv(&repo).exists(), "cargo-deny вызван повторно");

    // Новый коммит: судится он один.
    repo.write("b.txt", "b\n");
    commit(&repo, "второй");
    let run = repo.tool(&["push-check", "origin"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        first_line(&run).contains("1 commit(s) checked"),
        "{}",
        run.output()
    );
    assert_eq!(verdict_lines(&repo).len(), 2);

    // Плохой новый коммит отказан, а вердикты прежних остались.
    repo.write("c.txt", "c\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[FEAT](cli): без основания"]);
    let run = repo.tool(&["push-check", "origin"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        first_line(&run).contains("in 1 commit(s) to check"),
        "{}",
        run.output()
    );
    assert_eq!(verdict_lines(&repo).len(), 2);
}

#[test]
fn a_verdict_of_another_version_is_not_counted_and_is_kept() {
    let repo = deny_repo("pc-version");
    assert_eq!(repo.tool(&["push-check", "origin"]).code, 0);
    repo.set_tool_version("9.9.9");
    let run = repo.tool(&["push-check", "origin"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        first_line(&run).contains("1 commit(s) checked") && first_line(&run).contains("9.9.9"),
        "{}",
        run.output()
    );
    let lines = verdict_lines(&repo);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines.iter().any(|line| line.ends_with(" 9.9.9")));
    assert!(lines
        .iter()
        .any(|line| line.ends_with(&format!(" {VERSION}"))));
}

#[test]
fn the_remote_is_named_upstream_or_the_only_one() {
    let repo = TempRepo::new("pc-remote");
    repo.write("a.txt", "a\n");
    commit(&repo, "первый");
    // Удалённых нет: отказ с подсказкой и кодом.
    let run = repo.tool(&["push-check", "--format", "json"]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.stderr.contains("push-check <remote>"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().contains("\"code\":\"push-remote-unknown\""),
        "{}",
        run.output()
    );
    // Единственный удалённый берётся сам.
    repo.git(&["remote", "add", "origin", "/nonexistent/origin.git"]);
    let run = repo.tool(&["push-check", "--format", "json"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().contains("\"remote\":\"origin\""),
        "{}",
        run.output()
    );
    // Два удалённых без upstream: отказ; с upstream — берётся его удалённый.
    repo.git(&["remote", "add", "second", "/nonexistent/second.git"]);
    let run = repo.tool(&["push-check"]);
    assert_eq!(run.code, 2, "{}", run.output());
    repo.git(&["config", "branch.master.remote", "second"]);
    repo.git(&["config", "branch.master.merge", "refs/heads/master"]);
    let run = repo.tool(&["push-check", "--format", "json"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().contains("\"remote\":\"second\""),
        "{}",
        run.output()
    );
    // Названного удалённого нет: опечатка не превращается в проверку всей истории.
    let run = repo.tool(&["push-check", "orgin"]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(run.stderr.contains("not configured"), "{}", run.output());
}

#[test]
fn the_answer_is_one_verdict_line_first_and_fits_eight_kilobytes() {
    let repo = TempRepo::new("pc-budget");
    repo.write("a.txt", "a\n");
    commit(&repo, "первый");
    for number in 0..150 {
        repo.git(&[
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            &format!("[FEAT](cli): плохой коммит номер {number}"),
        ]);
    }
    remote_at(&repo, ZERO);
    let run = repo.tool(&["push-check", "origin"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        first_line(&run).starts_with("PUSH-CHECK REFUSED"),
        "{}",
        run.output()
    );
    assert!(
        run.output().len() <= 8192,
        "ответ {} байт",
        run.output().len()
    );
    assert!(run.stderr.contains("shown "), "{}", run.output());
    let json = repo.tool(&["push-check", "origin", "--format", "json"]);
    assert!(
        json.output().len() <= 8192,
        "ответ {} байт",
        json.output().len()
    );
    assert!(
        json.verdict().contains("\"code\":\"push-check-refused\""),
        "{}",
        json.output()
    );
}
