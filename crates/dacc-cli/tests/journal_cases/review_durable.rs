//! Привязка проверки долговечна (ADR-2026-079, работа w-review-binding-durable):
//! коммит, названный в `reviewed:`, обязан лежать в истории приземляемого
//! коммита. Висячий снимок (`git stash create`, `review snapshot`) в историю не
//! входит: ссылка на него снимается при приземлении, сборка мусора собирает его,
//! на чистом клоне его нет, и приземление, опирающееся на такую проверку, третья
//! сторона перепроверить не может. Отказ — код `review-not-durable`, и он один
//! для `work land`, `work done` и пересмотра приземлений калиткой. Ритуал, который
//! правило оставляет: содержание закоммичено, проверка называет этот коммит,
//! `work done` без путей приземляет коммит одного журнала.

use crate::common;
use crate::done_support;
use crate::independence_support;
use crate::recheck_support;
use crate::work_support;

use common::TempRepo;
use done_support::*;
use independence_support::*;
use recheck_support::*;

/// Работа w-010 радиуса Crate; захвата нет: автор — приземляющий a-anna.
fn repo(name: &str) -> TempRepo {
    indep_repo(name, &[("w-010", Some("Crate"))])
}

/// Приземляющий коммит без содержания: трейлер работы, дерево родителя.
fn landing_commit(repo: &TempRepo) {
    repo.git(&[
        "commit",
        "--allow-empty",
        "-q",
        "-m",
        "[CHORE](cli): приземляемый коммит",
        "-m",
        "Dacc-Work: w-010",
    ]);
}

/// `work done` под a-anna: содержание `paths` или без путей.
fn done_as_anna(repo: &TempRepo, paths: &[&str]) -> common::Run {
    let mut args = vec!["work", "done", "w-010", "-m", "[FEAT](cli): значение"];
    if !paths.is_empty() {
        args.push("--");
        args.extend(paths);
    }
    repo.tool_env(&args, &[("DACC_EXECUTOR", "a-anna")])
}

/// Проверка называет висячий снимок, `work land` отказывает кодом
/// `review-not-durable`, который называет коммит и совет; деревья сходятся, и
/// отказ именно о долговечности, а не о расхождении.
#[test]
fn land_refuses_a_review_that_names_a_dangling_snapshot() {
    let repo = repo("durable-land-dangling");
    feature(&repo);
    let dangling = dangling_snapshot(&repo);
    add_review_naming(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED], &dangling);
    repo.commit_work("[FEAT](cli): значение", "w-010");

    let run = land_as(&repo, "w-010", "a-anna");
    assert_refused(&run, "review-not-durable");
    let out = run.output();
    assert!(out.contains(&dangling), "{out}");
    assert!(out.contains("not in the history"), "{out}");
    assert!(out.contains("fix: "), "{out}");
    assert_not_landed(&repo, "w-010");
}

/// То же в `work done` с содержанием в путях: отказ до коммита, следов нет.
#[test]
fn done_refuses_a_review_that_names_a_dangling_snapshot() {
    let repo = repo("durable-done-dangling");
    feature(&repo);
    let dangling = dangling_snapshot(&repo);
    add_review_naming(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED], &dangling);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_as_anna(&repo, &["src/lib.rs", "tests/value.rs"]);
    assert_refused(&run, "review-not-durable");
    assert_refused_untouched(&repo, &run, &before, &journal);
}

/// Проверка называет коммит содержания из истории ветки: `work land` приземляет.
#[test]
fn land_accepts_a_review_that_names_a_commit_of_the_history() {
    let repo = repo("durable-land-ancestor");
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-010");
    let content = head(&repo);
    add_review_naming(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED], &content);
    landing_commit(&repo);

    work_support::assert_ok(&land_as(&repo, "w-010", "a-anna"));
    let journal = journal_at_head(&repo);
    assert!(
        journal.contains("event = \"landed\"\nwork = \"w-010\""),
        "{journal}"
    );
}

/// Содержание закоммичено, проверка называет этот коммит, `work done` без путей
/// на чистом дереве создаёт коммит приземления: он поверх записи проверки и
/// несёт только журнал.
#[test]
fn done_without_paths_lands_a_commit_that_carries_only_the_journal() {
    let repo = repo("durable-done-no-paths");
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-010");
    let content = head(&repo);
    add_review_naming(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED], &content);
    let review_commit = head(&repo);

    let run = done_as_anna(&repo, &[]);
    work_support::assert_ok(&run);
    assert_eq!(repo.git(&["rev-parse", "HEAD^"]).trim(), review_commit);
    let changed = repo.git(&["show", "--name-only", "--format=", "HEAD"]);
    assert_eq!(changed.trim(), "doc/journal.toml", "{changed}");
    let journal = journal_at_head(&repo);
    assert!(
        journal.contains("event = \"landed\"\nwork = \"w-010\"")
            && journal.contains("commit = \"self\""),
        "{journal}"
    );
    let status = repo.git(&["status", "--porcelain", "--untracked-files=no"]);
    assert!(status.is_empty(), "{status}");
}

/// Неотслеживаемый файл без путей в коммит приземления не попадает: путей нет, а
/// не «всё».
#[test]
fn done_without_paths_does_not_take_untracked_files() {
    let repo = repo("durable-done-untracked");
    feature(&repo);
    repo.commit_work("[FEAT](cli): значение", "w-010");
    let content = head(&repo);
    add_review_naming(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED], &content);
    repo.write("notes.txt", "заметка\n");

    work_support::assert_ok(&done_as_anna(&repo, &[]));
    let changed = repo.git(&["show", "--name-only", "--format=", "HEAD"]);
    assert_eq!(changed.trim(), "doc/journal.toml", "{changed}");
    assert!(repo.path("notes.txt").exists());
}

/// `commit` без путей на чистом дереве по-прежнему отказывает: пустых коммитов
/// без журнала нет, законно это только для `work done`.
#[test]
fn commit_without_paths_still_refuses_on_a_clean_tree() {
    let repo = repo("durable-commit-no-paths");
    let before = head(&repo);
    let run = repo.tool(&[
        "commit",
        "-m",
        "[CHORE](cli): пусто",
        "-m",
        "Dacc-Work: w-001",
    ]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict().ends_with("[no-paths-listed]"),
        "{}",
        run.output()
    );
    assert_eq!(head(&repo), before);
}

/// Диапазон с приземлением Crate-работы, записанным в журнал мимо хуков (как
/// пересмотр в CI и pre-push видит приземления на чистом клоне). Проверка
/// называет либо висячий снимок, либо коммит содержания из истории.
fn range(name: &str, durable: bool) -> (TempRepo, String) {
    let repo = recheck_repo(name, &[("w-010", Some("Crate"))]);
    let base = head(&repo);
    start(&repo, "w-010", "a-opus");
    feature(&repo);
    if durable {
        repo.commit_work("[FEAT](cli): значение", "w-010");
        let content = head(&repo);
        add_review_naming(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED], &content);
        landing_commit(&repo);
    } else {
        let dangling = dangling_snapshot(&repo);
        add_review_naming(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED], &dangling);
        repo.commit_work("[FEAT](cli): значение", "w-010");
    }
    let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));
    forge(&repo, &events("w-010", "a-anna", &commit, &tree, None));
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
    (repo, base)
}

fn range_gate(repo: &TempRepo, base: &str) -> common::Run {
    repo.tool(&["gate", "--journal-only", "--base", base, "--at", "HEAD"])
}

/// Пересмотр диапазона на чистом клоне называет `review-not-durable` для
/// приземления, чья проверка читала висячий снимок.
#[test]
fn the_range_recheck_names_a_dangling_review() {
    let (repo, base) = range("durable-range-dangling", false);
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-not-durable");
    assert!(run.stdout.contains("w-010"), "{}", run.output());
}

/// Контроль: тот же диапазон с проверкой, названной коммитом истории, проходит.
#[test]
fn the_range_recheck_passes_a_review_of_the_history() {
    let (repo, base) = range("durable-range-ancestor", true);
    assert_passes(&range_gate(&repo, &base));
}
