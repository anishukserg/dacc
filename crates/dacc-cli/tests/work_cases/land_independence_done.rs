//! Независимость проверки в `work done` (ADR-2026-066, работа w-land-independence):
//! команда пишет started, gate и landed разом, поэтому автор работы, которая не
//! была начата раньше, — приземляющий исполнитель; начатая через `work next`
//! работа несёт автора в событии started. Отказ не оставляет следов.

use crate::common;
use crate::done_support;
use crate::independence_support;
use crate::work_support;

use common::TempRepo;
use done_support::*;
use independence_support::*;

fn repo(name: &str) -> TempRepo {
    indep_repo(name, &[("w-010", Some("Crate")), ("w-011", Some("Crate"))])
}

fn finish(repo: &TempRepo, work: &str, executor: &str) -> common::Run {
    feature(repo);
    repo.tool_env(
        &[
            "work",
            "done",
            work,
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
        ],
        &[("DACC_EXECUTOR", executor)],
    )
}

/// `work done` без путей: содержание уже закоммичено снимком проверки
/// (`add_review`), и коммит приземления несёт один журнал (ADR-2026-079).
fn finish_committed(repo: &TempRepo, work: &str, executor: &str) -> common::Run {
    repo.tool_env(
        &["work", "done", work, "-m", "[FEAT](cli): значение"],
        &[("DACC_EXECUTOR", executor)],
    )
}

/// Без проверки работа радиуса Crate не приземляется через `work done`; коммита
/// нет, журнал нетронут, индекс чист.
#[test]
fn done_without_a_review_is_refused_and_leaves_no_trace() {
    let repo = repo("indep-done-missing");
    let before = head(&repo);
    let run = finish(&repo, "w-010", "a-anna");
    assert_refused(&run, "review-missing");
    assert_refused_untouched(&repo, &run, &before, "");
}

/// Работа, начатая не раньше `work done`, имеет автором приземляющего:
/// проверяющий с той же идентичностью, что приземляющий, отказывает сравнением
/// с автором.
#[test]
fn done_takes_the_landing_executor_as_the_author_of_an_unstarted_work() {
    let repo = repo("indep-done-author");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-opus2", &[RESOLVED]);
    let before = head(&repo);
    let run = finish_committed(&repo, "w-010", "a-opus");
    assert_refused(&run, "review-not-independent");
    let out = run.output();
    assert!(out.contains("reviewer vs author"), "{out}");
    assert!(out.contains("taken from the landing executor"), "{out}");
    assert_refused_untouched(&repo, &run, &before, "");
}

/// Запись review! из содержания приземляемого коммита не считается и здесь.
#[test]
fn done_does_not_count_a_review_in_its_own_paths() {
    let repo = repo("indep-done-own-paths");
    write_review(
        &repo,
        "v-001",
        "w-010",
        &profile_reviewer("a-sonnet"),
        &[RESOLVED],
    );
    feature(&repo);
    let before = head(&repo);
    let run = repo.tool_env(
        &[
            "work",
            "done",
            "w-010",
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
            "doc/review/v-001.rs",
        ],
        &[("DACC_EXECUTOR", "a-anna")],
    );
    assert_refused(&run, "review-missing");
    assert_refused_untouched(&repo, &run, &before, "");
}

/// Приземляет `work done` с подходящей записью из дерева до коммита; started
/// называет приземляющего автором.
#[test]
fn done_lands_with_an_independent_review_and_names_the_author_in_started() {
    let repo = repo("indep-done-lands");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    let run = finish_committed(&repo, "w-010", "a-anna");
    work_support::assert_ok(&run);
    let journal = journal_at_head(&repo);
    let started = journal
        .split("[[events]]\n")
        .find(|event| event.starts_with("event = \"started\"\nwork = \"w-010\""))
        .unwrap_or_else(|| panic!("нет started:\n{journal}"));
    assert!(started.contains("executor = \"a-anna\"\n"), "{journal}");
}

/// Автор — исполнитель события started, а не приземляющий: работа, начатая
/// `work next` под a-opus, приземляется `work done` под a-anna, и проверяющий a-opus2
/// отказывает сравнением с автором a-opus, а не с приземляющим.
#[test]
fn done_reads_the_author_from_the_started_event_of_work_next() {
    let repo = repo("indep-done-next");
    // `work next` берёт первую запланированную работу плана: w-001.
    let next = repo.tool_env(&["work", "next"], &[("DACC_EXECUTOR", "a-opus")]);
    assert_eq!(next.code, 0, "{}", next.output());
    let journal = journal_at_head(&repo);
    assert!(journal.contains("executor = \"a-opus\"\n"), "{journal}");

    // Радиус w-001 в плане — Crate.
    repo.write("doc/work/w-001.rs", &work_record("w-001", Some("Crate")));
    repo.commit_work("[PLAN](cli): радиус первой работы", "w-001");
    feature(&repo);
    add_review(&repo, "v-001", "w-001", "a-opus2", &[RESOLVED]);
    let run = finish_committed(&repo, "w-001", "a-anna");
    assert_refused(&run, "review-not-independent");
    let out = run.output();
    assert!(out.contains("reviewer vs author"), "{out}");
    assert!(out.contains("a-opus"), "{out}");
    assert!(!out.contains("taken from the landing executor"), "{out}");
}
