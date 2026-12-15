//! Закрытие среза в коммите последней работы (ADR-2026-063, работа
//! w-slice-autoclose): `work done` последней незавершённой работы среза с
//! исполняемым контрактом несёт событие closed в том же коммите; иначе срез
//! остаётся открытым, и ответ называет причину. Подсказка после планового
//! коммита не зовёт `work land`: плановый коммит основанием приземления не служит.
#![expect(
    clippy::missing_assert_message,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]

mod common;
mod done_support;
mod work_support;

use common::{Run, TempRepo};
use done_support::*;
use work_support::*;

const CLOSED: &str = "event = \"closed\"\nslice = \"s-001\"";

/// Репозиторий, где w-002 — последняя незавершённая работа среза s-001:
/// остальные сняты.
fn last_work_repo(name: &str) -> TempRepo {
    let repo = done_repo(name);
    for work in ["w-001", "w-003", "w-004"] {
        assert_eq!(
            repo.tool(&["work", "drop", work, "--reason", "снята"]).code,
            0
        );
    }
    repo
}

fn land_value(repo: &TempRepo) -> Run {
    feature(repo);
    done(
        repo,
        "w-002",
        &[
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
        ],
    )
}

fn next_line(run: &Run) -> Option<&str> {
    run.stdout.lines().find(|line| line.starts_with("next: "))
}

/// (a) Последняя работа среза с исполняемым контрактом: тот же единственный
/// коммит несёт closed; состояние и status видят срез закрытым.
#[test]
fn done_of_the_last_work_closes_the_slice_in_the_same_commit() {
    let repo = last_work_repo("autoclose-last");
    let before = commits(&repo);
    let run = land_value(&repo);
    assert_ok(&run);
    assert_eq!(commits(&repo), before + 1, "{}", run.output());

    let journal = journal_at_head(&repo);
    assert_eq!(journal.matches(CLOSED).count(), 1, "{journal}");
    let landed = journal
        .find("event = \"landed\"\nwork = \"w-002\"")
        .unwrap();
    assert!(journal.find(CLOSED).unwrap() > landed, "{journal}");
    assert_eq!(
        next_line(&run),
        Some("next: cargo dacc work next"),
        "{}",
        run.output()
    );
    let refused = repo.tool(&["slice", "close", "s-001"]);
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(
        refused.verdict().contains("already closed"),
        "{}",
        refused.output()
    );
    let status = repo.tool(&["status"]);
    assert!(
        !status.stdout.contains("slice close s-001"),
        "{}",
        status.output()
    );
    let gate = repo.tool(&["gate"]);
    assert_eq!(gate.code, 0, "{}", gate.output());
}

/// (b) Контракт среза не исполняется: работа приземлена, срез открыт, ответ
/// называет причину и не зовёт `slice close`, пока причина не устранена.
#[test]
fn done_leaves_the_slice_open_when_its_contract_fails() {
    let repo = last_work_repo("autoclose-contract");
    repo.write(
        "doc/invariant/i-001.rs",
        "dacc_knowledge::invariant!(\"i-001\",\n    specification: crate::rfc::rfc_001,\n    status: InvariantStatus::Planned,\n    statement: NonEmptyStr::new(\"инвариант\"),\n    rationale: \"обоснование\",\n    enforced_by: &[],\n    tests: &[crate::anchor::plan_ir],\n);\n",
    );
    repo.commit_work("[CHORE](cli): черновик инварианта", "w-001");
    let before = commits(&repo);
    let run = land_value(&repo);
    assert_ok(&run);
    assert_eq!(commits(&repo), before + 1, "{}", run.output());
    assert!(
        !journal_at_head(&repo).contains(CLOSED),
        "{}",
        journal_at_head(&repo)
    );
    assert!(
        state_of(&repo, "w-002").contains("landed"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("s-001 stays open") && run.stdout.contains("Enforced"),
        "{}",
        run.output()
    );
    let next = next_line(&run).expect("next: есть");
    assert!(next.starts_with("next: fix "), "{}", run.output());
    assert!(next.ends_with("cargo dacc slice close s-001"), "{next}");
    assert_eq!(repo.tool(&["slice", "close", "s-001"]).code, 1);
}

/// (c) Работа не последняя: closed нет, следующий шаг — допуск работы.
#[test]
fn done_of_a_work_that_is_not_the_last_does_not_close() {
    let repo = done_repo("autoclose-not-last");
    let before = commits(&repo);
    let run = land_value(&repo);
    assert_ok(&run);
    assert_eq!(commits(&repo), before + 1, "{}", run.output());
    assert!(!journal_at_head(&repo).contains("event = \"closed\""));
    assert_eq!(
        next_line(&run),
        Some("next: cargo dacc work next"),
        "{}",
        run.output()
    );
}

/// Плановый коммит — только записи работ реестра — основанием приземления не
/// служит: подсказка зовёт сделать работу и приземлить её `work done`.
#[test]
fn a_planning_commit_asks_to_implement_then_done_not_to_land() {
    let repo = planned_repo("autoclose-planning");
    repo.write(
        "doc/work/w-002.rs",
        "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"Вторая работа, уточнена\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
    );
    let edit = repo.tool(&[
        "commit",
        "-m",
        "[PLAN](work): уточнение w-002",
        "-m",
        "Dacc-Work: w-002",
        "--",
        "doc/work/w-002.rs",
    ]);
    assert_ok(&edit);
    assert_eq!(
        next_line(&edit),
        Some("next: implement w-002, then cargo dacc work done w-002"),
        "{}",
        edit.output()
    );

    repo.write(
        "doc/work/w-005.rs",
        "dacc_work::work!(5,\n    title: NonEmptyStr::new(\"Новая работа\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
    );
    let create = repo.tool(&[
        "commit",
        "-m",
        "[PLAN](work): работа w-005",
        "-m",
        "Dacc-Work: w-005",
        "--",
        "doc/work/w-005.rs",
    ]);
    assert_ok(&create);
    assert_eq!(
        next_line(&create),
        Some("next: implement w-005, then cargo dacc work done w-005"),
        "{}",
        create.output()
    );

    // Коммит содержания по-прежнему зовёт приземлить.
    repo.write("new.txt", "new\n");
    let content = repo.tool(&[
        "commit",
        "-m",
        "[FIX](cli): правка",
        "-m",
        "Dacc-Work: w-002",
        "--",
        "new.txt",
    ]);
    assert_ok(&content);
    assert_eq!(
        next_line(&content),
        Some("next: cargo dacc work land w-002"),
        "{}",
        content.output()
    );
}
