//! Советы отказов, найденные пробным переводом nerpa (работа w-trial-refusals): отказ
//! `no-paths-listed` у `work done` называет `work done`, а не `commit`, и путь для работы, чьи
//! коммиты уже сделаны. У `commit` совет прежний.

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

/// `work done` без путей и без изменённых файлов: совет называет свою команду и посадку по уже
/// сделанным коммитам.
#[test]
fn work_done_without_paths_advises_work_done_and_land_by_commit() {
    let repo = planned_repo("trial-hint-done-no-paths");
    let run = repo.tool(&["work", "done", "w-001", "-m", "[CHORE](cli): правка"]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "WORK REFUSED: work done w-001: no paths listed and no modified tracked files to commit by default [no-paths-listed]"
    );
    assert_eq!(
        fix_of(&run),
        "list the paths after --: cargo dacc work done w-001 -m \"<subject>\" -- <paths>; a work whose commits are already made lands with cargo dacc work land w-001 --commit <sha>"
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
