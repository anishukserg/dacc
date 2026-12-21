//! Советы отказов, найденные пробным переводом (работа w-trial-refusals): отказ `no-paths-listed`
//! называет `commit`; у `work done` — коммит содержимого и `work done` без путей: без путей на
//! чистом дереве он приземляет коммит одного журнала, если у работы есть содержимое, и отказывает,
//! если нет (работа w-review-binding-durable, ADR-2026-079).

use crate::common;
use crate::work_support;

use common::Run;
use work_support::planned_repo;

fn fix_of(run: &Run) -> String {
    run.stdout
        .lines()
        .find_map(|line| line.strip_prefix("fix: "))
        .unwrap_or_default()
        .to_owned()
}

/// `work done` без путей у работы без содержимого (её коммиты не меняют ничего, кроме
/// журнала и записей плана): совет называет коммит содержимого с трейлером работы и
/// `work done` без путей, а не `commit` (ADR-2026-079).
#[test]
fn work_done_without_paths_of_a_work_without_content_advises_work_done() {
    let repo = planned_repo("trial-hint-done-no-content");
    let run = repo.tool(&["work", "done", "w-002", "-m", "[CHORE](cli): правка"]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "WORK REFUSED: work done w-002: no paths listed and no modified tracked files to commit by default, and no commit of the work carries content (the journal and the plan records do not): there is nothing to land [no-paths-listed]"
    );
    assert_eq!(
        fix_of(&run),
        "commit the content of the work with the trailer Dacc-Work: w-002 (cargo dacc commit -m \"<subject>\" -m \"Dacc-Work: w-002\" -- <paths>), then cargo dacc work done w-002 -m \"<subject>\" lands it without paths; or list the paths after --: cargo dacc work done w-002 -m \"<subject>\" -- <paths>"
    );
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
