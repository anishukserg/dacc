//! Советы отказов, найденные пробным переводом (работа w-trial-refusals): отказ `no-paths-listed`
//! называет `commit`. У `work done` этого отказа больше нет: без путей на чистом дереве он
//! приземляет коммит одного журнала (работа w-review-binding-durable, ADR-2026-079).

mod common;
mod work_support;

use common::Run;
use work_support::planned_repo;

fn fix_of(run: &Run) -> String {
    run.stdout
        .lines()
        .find_map(|line| line.strip_prefix("fix: "))
        .unwrap_or_default()
        .to_owned()
}

/// `commit` без путей: совет прежний, про `commit`.
#[test]
fn commit_without_paths_keeps_its_advice() {
    let repo = planned_repo("trial-hint-commit-no-paths");
    let run = repo.tool(&[
        "commit",
        "-m",
        "[CHORE](cli): правка",
        "-m",
        "Dacc-Work: w-001",
    ]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict()
            .contains("no paths listed and no modified tracked files to commit by default"),
        "{}",
        run.output()
    );
    assert!(!run.verdict().contains("work done"), "{}", run.output());
    assert_eq!(
        fix_of(&run),
        "list the paths after --: cargo dacc commit -m \"<subject>\" -m \"Dacc-Work: <w-slug>\" -- <paths>"
    );
}
