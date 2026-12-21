//! `cargo dacc commit` и ярус записей (ADR-2026-077, работа w-gate-records-tier):
//! команда не гонит калитку сама, калитку гонит хук pre-commit внутри
//! `git commit`, и гонит один раз. Флаг `--commit-tier` доходит до хука
//! переменной окружения и выключает ярус записей для записей реестра.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;
use crate::work_support;

use common::tier::{chosen, install_hook};
use common::TempRepo;
use std::fs;
use work_support::planned_repo;

/// Репозиторий с планом, хуком commit-msg в дереве и хуком pre-commit рядом
/// с ним; запись реестра ждёт коммита.
fn repo_with_a_record(name: &str) -> TempRepo {
    let repo = planned_repo(name);
    install_hook(&repo);
    // Хуки лежат в разных каталогах: commit-msg — в дереве, pre-commit — снаружи.
    let hooks = repo.beside("hooks");
    let commit_msg = repo.path("hooks/commit-msg");
    fs::copy(&commit_msg, hooks.join("commit-msg")).expect("commit-msg рядом");
    repo.write("doc/adr/adr-001.rs", "// решение\n");
    repo
}

/// `cargo dacc commit` записи с журналом хука; журнал как текст.
fn commit(repo: &TempRepo, extra: &[&str]) -> (i32, String) {
    let log = repo.beside("commit.log");
    let log_path = log.to_str().expect("путь в UTF-8").to_owned();
    let mut args = vec![
        "commit",
        "-m",
        "[PLAN](cli): решение",
        "-m",
        "Dacc-Work: w-001",
        "--log",
        &log_path,
    ];
    args.extend_from_slice(extra);
    args.extend(["--", "doc/adr/adr-001.rs"]);
    let run = repo.tool(&args);
    let text = fs::read_to_string(&log).unwrap_or_default();
    (run.code, text)
}

#[test]
fn the_commit_command_runs_the_gate_once_and_in_the_records_tier() {
    let repo = repo_with_a_record("tier-commit");
    let (code, log) = commit(&repo, &[]);
    // У пробного репозитория нет Cargo.toml: калитка отказывает после выбора.
    assert_ne!(code, 0, "{log}");
    assert!(
        chosen(&log).starts_with("pre-commit: records tier"),
        "{log}"
    );
    assert_eq!(log.matches("pre-commit: records tier").count(), 1, "{log}");
    assert_eq!(log.matches("pre-commit: commit tier").count(), 0, "{log}");
}

#[test]
fn the_flag_commit_tier_of_the_commit_command_reaches_the_hook() {
    let repo = repo_with_a_record("tier-commit-flag");
    let (code, log) = commit(&repo, &["--commit-tier"]);
    assert_ne!(code, 0, "{log}");
    assert!(chosen(&log).starts_with("pre-commit: commit tier"), "{log}");
    assert!(chosen(&log).contains("--commit-tier"), "{log}");
    assert_eq!(log.matches("pre-commit: records tier").count(), 0, "{log}");
}
