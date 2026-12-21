//! Сценарии команд commit и msg-check (решение 8), перенесённые из самотеста
//! правил коммитов: каждая проверка обязана отвергать то, против чего написана,
//! а корректный коммит — проходить ровно с перечисленными путями.
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;

use common::{Run, TempRepo};
use std::fs;
use std::path::Path;

const OK: &str = "[FEAT](cli): новый файл и удаление старого\n\nDacc-Work: w-001\n";

/// Репозиторий с таксономией, работой w-001, хуком commit-msg и базовым
/// коммитом, прошедшим этот хук.
fn planned_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Knowledge, Cli],\n}\n",
    );
    repo.write("doc/work/w-001.rs", "work\n");
    repo.write("old/file.txt", "old\n");
    repo.write("unrelated.txt", "unrelated\n");
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): база",
        "-m",
        "Dacc-Work: w-001",
    ]);
    repo
}

/// `commit -F <сообщение> <доп. аргументы> -- <пути>`.
fn commit(repo: &TempRepo, message: &str, extra: &[&str], paths: &[&str]) -> Run {
    let file = repo.outside("message.txt", message);
    let mut args = vec!["commit", "-F", file.to_str().expect("путь в UTF-8")];
    args.extend_from_slice(extra);
    args.push("--");
    args.extend_from_slice(paths);
    repo.tool(&args)
}

/// Revert проходит форму темы как отменяемая тема (работа w-revert-subject):
/// git пишет Revert "…", обёртка не мешает проверке внутренней темы — тип,
/// область, точка и предел длины берутся от неё, вложенная обёртка
/// разворачивается, тема без формы внутри отказывается.
#[test]
fn revert_subject_is_checked_as_the_subject_it_reverts() {
    let repo = planned_repo("revert-subject");
    repo.write("new.txt", "new\n");
    let run = commit(
        &repo,
        "Revert \"[FEAT](cli): новый файл\"\n\nThis reverts commit deadbeef.\n\nDacc-Work: w-001\n",
        &[],
        &["new.txt"],
    );
    assert_eq!(run.code, 0, "{}", run.output());

    repo.write("other.txt", "other\n");
    let run = commit(
        &repo,
        "Revert \"Revert \"[FEAT](cli): новый файл\"\"\n\nThis reverts commit deadbeef.\n\nDacc-Work: w-001\n",
        &[],
        &["other.txt"],
    );
    assert_eq!(run.code, 0, "{}", run.output());

    repo.write("third.txt", "third\n");
    let run = commit(
        &repo,
        "Revert \"fix: без формы\"\n\nThis reverts commit deadbeef.\n\nDacc-Work: w-001\n",
        &[],
        &["third.txt"],
    );
    assert_eq!(run.code, 4, "{}", run.output());
    assert!(
        run.output().contains("subject is not in the form"),
        "{}",
        run.output()
    );
}

#[test]
fn malformed_message_is_refused_before_commit() {
    let repo = planned_repo("malformed-message");
    repo.write("new.txt", "new\n");
    let head = repo.git(&["rev-parse", "HEAD"]);
    for (label, message) in [
        ("тема без типа", "новый файл\n\nDacc-Work: w-001\n"),
        (
            "тип вне набора",
            "[FEATURE](cli): новый файл\n\nDacc-Work: w-001\n",
        ),
        (
            "область вне таксономии",
            "[FEAT](wal): новый файл\n\nDacc-Work: w-001\n",
        ),
        (
            "точка в конце темы",
            "[FEAT](cli): новый файл.\n\nDacc-Work: w-001\n",
        ),
        ("без основания", "[FEAT](cli): новый файл\n"),
    ] {
        let run = commit(&repo, message, &[], &["new.txt"]);
        assert_eq!(run.code, 4, "{label}: {}", run.output());
        assert!(
            run.verdict().starts_with("COMMIT REFUSED: "),
            "{label}: {}",
            run.output()
        );
    }
    assert_eq!(
        repo.git(&["rev-parse", "HEAD"]),
        head,
        "отвергнутое сообщение создало коммит"
    );
}

#[test]
fn work_outside_the_plan_is_refused_by_the_hook() {
    let repo = planned_repo("work-outside-plan");
    repo.write("new.txt", "new\n");
    let message = "[FEAT](cli): новый файл\n\nDacc-Work: w-0099\n";
    let run = commit(&repo, message, &[], &["new.txt"]);
    assert_eq!(run.code, 4, "{}", run.output());
    assert!(
        run.stderr.contains("work w-0099 is not in the commit tree"),
        "{}",
        run.output()
    );
    assert_eq!(
        repo.git(&["diff", "--cached", "--name-only"]),
        "",
        "отказ оставил пути в индексе"
    );
}

#[test]
fn log_takes_hook_output_and_terminal_keeps_refusal_lines() {
    let repo = planned_repo("refusal-log");
    repo.write("new.txt", "new\n");
    let log = repo.outside("commit.log", "");
    let message = "[FEAT](cli): новый файл\n\nDacc-Work: w-0099\n";
    let run = commit(
        &repo,
        message,
        &["--log", log.to_str().expect("путь в UTF-8")],
        &["new.txt"],
    );
    assert_eq!(run.code, 4, "{}", run.output());
    assert!(
        run.stdout
            .contains("  - [work-not-in-tree] work w-0099 is not in the commit tree"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("full output:"), "{}", run.output());
    assert!(
        run.verdict().starts_with("COMMIT REFUSED: "),
        "{}",
        run.output()
    );
    let logged = fs::read_to_string(&log).expect("журнал");
    assert!(
        logged.contains("work w-0099 is not in the commit tree"),
        "{logged}"
    );
}

#[test]
fn paths_are_required() {
    let repo = planned_repo("paths-required");
    let run = commit(&repo, OK, &[], &[]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict().contains("no paths listed"),
        "{}",
        run.output()
    );
}

#[test]
fn nothing_to_commit_differs_from_refusal() {
    let repo = planned_repo("nothing-to-commit");
    let run = commit(&repo, OK, &[], &["doc"]);
    assert_eq!(run.code, 5, "{}", run.output());
    assert!(
        run.verdict().contains("nothing to commit"),
        "{}",
        run.output()
    );
}

#[test]
fn commit_takes_exactly_the_listed_paths() {
    let repo = planned_repo("exact-paths");
    repo.write("new.txt", "new\n");
    repo.write("unrelated.txt", "unrelated\nchanged\n");
    fs::remove_dir_all(repo.path("old")).expect("old удалён");
    let run = commit(&repo, OK, &[], &["new.txt", "old"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
    let mut changed: Vec<String> = repo
        .git(&["show", "--name-status", "--format=", "HEAD"])
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();
    changed.sort();
    assert_eq!(changed, ["A\tnew.txt", "D\told/file.txt"]);
    assert_eq!(
        repo.git_code(&["diff", "--quiet", "--", "unrelated.txt"]),
        1,
        "чужое изменение пропало из рабочего дерева"
    );
}

#[test]
fn held_lock_waits_and_times_out() {
    let repo = planned_repo("held-lock");
    repo.write("new.txt", "new\n");
    let lock = repo.path(".git/dacc-commit.lock");
    fs::write(&lock, format!("{}\n", std::process::id())).expect("блокировка записана");
    let run = commit(&repo, OK, &["--timeout", "1"], &["new.txt"]);
    assert_eq!(run.code, 3, "{}", run.output());
    assert!(
        run.verdict().contains("commit lock not acquired"),
        "{}",
        run.output()
    );
    assert!(lock.exists(), "ожидающий снял живую блокировку");
}

#[test]
fn lock_of_a_dead_process_is_taken_over() {
    // Без /proc смерть держателя не определяется: блокировка ждёт тайм-аута, и
    // проверять здесь нечего.
    if !Path::new("/proc/self").exists() {
        return;
    }
    let repo = planned_repo("dead-lock");
    repo.write("new.txt", "new\n");
    let lock = repo.path(".git/dacc-commit.lock");
    fs::write(&lock, format!("{}\n", u32::MAX)).expect("блокировка записана");
    let run = commit(&repo, OK, &["--timeout", "5"], &["new.txt"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(!lock.exists(), "блокировка осталась после коммита");
}

#[test]
fn path_already_removed_with_git_rm_is_committed() {
    // `git rm` убирает путь и из рабочего дерева, и из индекса. git add по
    // такому пути не находит ничего и отказывает, хотя удаление — законное
    // изменение, которое надо закоммитить.
    let repo = planned_repo("git-rm-path");
    repo.git(&["rm", "-q", "old/file.txt"]);
    let run = commit(&repo, OK, &[], &["old/file.txt"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        repo.git(&["show", "--name-status", "--format=", "HEAD"])
            .trim(),
        "D\told/file.txt"
    );
}

#[test]
fn path_unknown_to_git_is_refused() {
    // Контроль: путь, которого нет ни в рабочем дереве, ни в индексе, ни в
    // HEAD, — опечатка, а не удаление.
    let repo = planned_repo("unknown-path");
    repo.write("new.txt", "new\n");
    let head = repo.git(&["rev-parse", "HEAD"]);
    let run = commit(&repo, OK, &[], &["new.txt", "nosuch.txt"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.verdict().contains("git add failed"), "{}", run.output());
    assert_eq!(
        repo.git(&["rev-parse", "HEAD"]),
        head,
        "опечатка создала коммит"
    );
}

/// Первый коммит в репозитории без истории делает сам инструмент: он стейджит
/// перечисленные пути и проверяет основание по дереву будущего коммита.
#[test]
fn first_commit_in_an_empty_repository_is_made_by_the_tool() {
    let repo = TempRepo::new("first-commit");
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Knowledge, Cli],\n}\n",
    );
    repo.write("doc/work/w-001.rs", "work\n");
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    let run = commit(&repo, OK, &[], &["doc/taxonomy.rs", "doc/work/w-001.rs"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(!repo.git(&["rev-parse", "HEAD"]).is_empty());
}
