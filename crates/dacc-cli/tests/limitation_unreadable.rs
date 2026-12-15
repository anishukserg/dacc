//! `status` и статусы ограничения, которых команды не читают (ADR-2026-078, работа
//! w-1-1-0-limitation-status): нечитаемая запись названа в `status` числом и первыми slug'ами, а
//! принятая записью с полным путём перед типом считается принятой. Настоящие команды на временном
//! репозитории. Рядом `limitation_accepted.rs`; его размер у предела `r-file-size`, поэтому тесты
//! нечитаемого статуса стоят в отдельном файле.
#![expect(
    clippy::redundant_closure_for_method_calls,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]

mod common;
mod work_support;

use common::json::{parse, Json};
use common::{Run, TempRepo};
use work_support::planned_repo;

/// Запись ограничения: статус — текст секции после `;`, как есть.
fn limitation(slug: &str, title: &str, section: &str) -> String {
    format!(
        "dacc_work::limitation!({slug:?},\n    title: NonEmptyStr::new({title:?}),\n    \
         violated: NonEmptyStr::new(\"Расхождение\"){section}\n);\n"
    )
}

fn run(repo: &TempRepo, args: &[&str]) -> Run {
    let run = repo.tool(args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.output());
    run
}

fn json(repo: &TempRepo, args: &[&str]) -> Json {
    parse(&run(repo, args).stdout)
}

/// Репозиторий с четырьмя нечитаемыми записями и одной принятой записью с полным путём.
fn with_unreadable(name: &str) -> TempRepo {
    let repo = planned_repo(name);
    for (slug, section) in [
        ("l-call", ";\n    status: LimitationStatus::Live.clone()"),
        (
            "l-cond",
            ";\n    status: if true { LimitationStatus::Live } else { LimitationStatus::Live }",
        ),
        ("l-const", ";\n    status: HIDDEN"),
        ("l-extra", ";\n    status: HIDDEN_TOO"),
    ] {
        repo.write(
            &format!("doc/limitation/{slug}.rs"),
            &limitation(slug, "Нечитаемое", section),
        );
    }
    repo.write(
        "doc/limitation/l-full.rs",
        &limitation(
            "l-full",
            "Принятое полным путём",
            ";\n    status: dacc::LimitationStatus::Accepted(dacc::NonEmptyStr::new(\"не чиним\"))",
        ),
    );
    repo
}

/// `status` называет нечитаемые статусы: число и первые три slug'а, с подсказкой одной строкой, а
/// принятую записью с полным путём (`dacc::LimitationStatus::Accepted(dacc::NonEmptyStr::new(…))`)
/// считает принятой. Нечитаемая запись легальна для компилятора, поэтому это сведение, а не отказ:
/// код выхода, вердикт и счёт пунктов прежние.
#[test]
fn status_names_the_unreadable_statuses_and_counts_a_full_path_as_accepted() {
    let repo = with_unreadable("limitation-status-unreadable");
    let text = run(&repo, &["status"]);
    assert!(
        text.stdout
            .contains("accepted limitations: 1 (cargo dacc ls limitation --status accepted)\n"),
        "{}",
        text.output()
    );
    assert!(
        text.stdout.contains(
            "unreadable limitation statuses: 4 (l-call, l-cond, l-const, +1 more; cargo dacc ls limitation --status unreadable): write the status in one of the three forms\n"
        ),
        "{}",
        text.output()
    );
    assert_eq!(text.verdict(), "STATUS OK (clean)", "{}", text.output());
    assert!(
        text.stdout.contains("next: cargo dacc work next\n"),
        "{}",
        text.output()
    );
    assert!(text.stdout.len() <= 2048, "{}", text.stdout.len());
    let unreadable = run(&repo, &["ls", "limitation", "--status", "unreadable"]).stdout;
    assert_eq!(unreadable.lines().count(), 4, "{unreadable}");
    let accepted = run(&repo, &["ls", "limitation", "--status", "accepted"]).stdout;
    assert_eq!(
        accepted,
        "l-full  accepted  Принятое полным путём — не чиним\n"
    );
}

/// Машинный ответ несёт тот же перечень ключом `unreadable_limitations`, а счёт принятых и вердикт
/// прежние: ключа у дерева без нечитаемых записей нет, его ответ не меняется ни на байт.
#[test]
fn status_json_carries_the_unreadable_statuses_only_when_there_are_some() {
    let repo = with_unreadable("limitation-status-unreadable-json");
    let answer = parse(&run(&repo, &["status", "--format", "json"]).stdout);
    assert_eq!(answer.get("accepted_limitations").number(), Some(1));
    let unreadable = answer.get("unreadable_limitations");
    assert_eq!(unreadable.get("count").number(), Some(4));
    let slugs: Vec<&str> = unreadable
        .get("slugs")
        .list()
        .iter()
        .map(|slug| slug.text())
        .collect();
    assert_eq!(slugs, ["l-call", "l-cond", "l-const"]);
    assert_eq!(answer.get("items").number(), Some(0));
    assert_eq!(answer.get("verdict").text(), "STATUS OK (clean)");
    let clean = json(
        &planned_repo("limitation-status-readable"),
        &["status", "--format", "json"],
    );
    assert!(!clean.keys().contains(&"unreadable_limitations"));
}
