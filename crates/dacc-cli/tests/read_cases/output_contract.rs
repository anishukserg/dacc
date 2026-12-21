//! Контракт ответа инструмента (ADR-2026-064): последняя строка — вердикт;
//! отказ называет причину до журнала, затем `fix:` с командой исправления и
//! `next:` с командой ритуала. Агенту не нужны git, grep и cat, чтобы понять
//! отказ. Полнота таблицы подсказок держится юнит-тестом `hint::tests`.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;
use crate::work_support;

use common::{Run, TempRepo};
use work_support::*;

/// Первые слова допустимых строк вердикта: старый формат не меняется.
const VERDICTS: [&str; 7] = [
    "COMMIT OK ",
    "COMMIT REFUSED: ",
    "WORK REFUSED: ",
    "GATE OK",
    "GATE FAIL: ",
    "MSG-CHECK OK",
    "MSG-CHECK REFUSED",
];

/// Последняя строка вывода — вердикт: контракт для любой команды.
fn assert_ends_with_verdict(run: &Run) {
    assert!(
        VERDICTS
            .iter()
            .any(|prefix| run.verdict().starts_with(prefix)),
        "the last line is not a verdict: {:?}\n{}",
        run.verdict(),
        run.output()
    );
}

/// Строки стандартного вывода.
fn lines(run: &Run) -> Vec<&str> {
    run.stdout.lines().collect()
}

/// Номер строки, начинающейся с `prefix`.
fn position(run: &Run, prefix: &str) -> usize {
    lines(run)
        .iter()
        .position(|line| line.starts_with(prefix))
        .unwrap_or_else(|| panic!("no line starting with {prefix:?}:\n{}", run.output()))
}

/// `commit -F <сообщение> -- <пути>`.
fn commit(repo: &TempRepo, message: &str, paths: &[&str]) -> Run {
    let file = repo.outside("message.txt", message);
    let mut args = vec![
        "commit",
        "--no-regen",
        "-F",
        file.to_str().expect("путь в UTF-8"),
        "--",
    ];
    args.extend_from_slice(paths);
    repo.tool(&args)
}

/// Репозиторий плана с хуком pre-commit, вызывающим калитку инструмента.
fn gated_repo(name: &str) -> TempRepo {
    let repo = planned_repo(name);
    repo.executable(
        "hooks/pre-commit",
        &format!("#!/bin/sh\nexec '{}' hook pre-commit\n", common::BIN),
    );
    repo
}

const BASED: &str = "Dacc-Work: w-001\n";

/// Устаревший AGENTS.md в дереве коммита: калитка отказывает, и отказ коммита
/// называет шаг калитки и код, а не «see the output».
#[test]
fn a_gate_refusal_names_its_cause_and_the_exact_fix() {
    let repo = gated_repo("contract-gate-directives");
    repo.write("AGENTS.md", "# Agent directives\n\nстарое\n");
    let run = commit(
        &repo,
        &format!("[FIX](cli): директивы\n\n{BASED}"),
        &["AGENTS.md"],
    );
    assert_eq!(run.code, 4, "{}", run.output());
    assert_ends_with_verdict(&run);
    let verdict = run.verdict();
    assert!(verdict.starts_with("COMMIT REFUSED: "), "{verdict}");
    assert!(verdict.contains("AGENTS.md is stale"), "{verdict}");
    assert!(verdict.ends_with("[directives-stale]"), "{verdict}");
    assert!(!verdict.contains("see the output"), "{verdict}");

    let cause = position(&run, "cause: ");
    let fix = position(&run, "fix: ");
    assert!(
        cause < fix && fix < lines(&run).len() - 1,
        "{}",
        run.output()
    );
    assert!(
        lines(&run)[cause].contains("AGENTS.md is stale"),
        "{}",
        run.output()
    );
    assert_eq!(
        lines(&run)[fix],
        "fix: cargo dacc emit all, and name the regenerated file among the commit paths"
    );
    assert!(
        fix - cause <= 11,
        "more than 10 log lines: {}",
        run.output()
    );
}

/// Устаревший снимок рабочего пространства: исправление — `emit workspace`.
#[test]
fn a_stale_workspace_snapshot_points_at_emit_workspace() {
    let repo = gated_repo("contract-gate-workspace");
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    repo.write(
        "crates/alpha/Cargo.toml",
        "[package]\nname = \"alpha\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("crates/alpha/src/lib.rs", "//! Alpha.\n");
    repo.write(
        "doc/workspace.tsv",
        "# порождено cargo dacc emit workspace — не править\nstale\tcrates/stale\tsrc/lib.rs\tlints=own\tbuild=no\tdeps=\n",
    );
    let run = commit(
        &repo,
        &format!("[FIX](cli): снимок\n\n{BASED}"),
        &["Cargo.toml", "crates", "doc/workspace.tsv"],
    );
    assert_eq!(run.code, 4, "{}", run.output());
    assert!(
        run.verdict().ends_with("[workspace-stale]"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("fix: cargo dacc emit workspace, and name the regenerated file among the commit paths\n"),
        "{}",
        run.output()
    );
    assert!(position(&run, "fix: ") < lines(&run).len() - 1);
}

/// Сообщение без трейлера основания: вердикт называет код проверки, а не общий
/// отказ, и `fix:` называет трейлер.
#[test]
fn a_message_without_a_basis_names_the_problem_code() {
    let repo = planned_repo("contract-msg-basis");
    repo.write("new.txt", "new\n");
    let run = commit(&repo, "[FIX](cli): без основания\n", &["new.txt"]);
    assert_eq!(run.code, 4, "{}", run.output());
    assert_ends_with_verdict(&run);
    assert!(
        run.verdict().ends_with("[basis-trailer-missing]"),
        "{}",
        run.output()
    );
    let fix = lines(&run)[position(&run, "fix: ")];
    assert!(fix.contains("Dacc-Work: <w-slug>"), "{fix}");
}

/// Ослабление храповика без причины отклоняет хук commit-msg: вердикт несёт
/// его код и причину, а не `commit-failed`.
#[test]
fn a_hook_refusal_surfaces_the_hook_code() {
    let repo = TempRepo::new("contract-msg-loosening");
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n",
    );
    repo.write(
        "doc/work/w-dec.rs",
        "dacc_work::work!(\"w-dec\",\n    title: NonEmptyStr::new(\"Решение\"),\n    origin: WorkOrigin::Decision { adr: crate::adr::a_x },\n);\n",
    );
    repo.write(
        "Cargo.lock",
        "version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"1.0.0\"\n",
    );
    // Дерево закрепляет dacc-work 1.0.0: инструмент той же версии (ADR-2026-076).
    repo.set_tool_version("1.0.0");
    repo.write("dacc.toml", "doctest_floor = \"47\"\n");
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    repo.commit_work("[CHORE](cli): база", "w-dec");
    repo.write("dacc.toml", "doctest_floor = \"40\"\n");
    let run = commit(
        &repo,
        "[FEAT](cli): ослабление\n\nDacc-Work: w-dec\n",
        &["dacc.toml"],
    );
    assert_eq!(run.code, 4, "{}", run.output());
    assert_ends_with_verdict(&run);
    assert!(
        run.verdict().ends_with("[loosening-unstated]"),
        "{}",
        run.output()
    );
    assert!(!run.verdict().contains("commit-failed"), "{}", run.output());
    assert!(
        run.stdout
            .contains("fix: add the trailer \"Dacc-Loosen: <reason>\" to the message\n"),
        "{}",
        run.output()
    );
}

/// Коммит работы, которая ещё не приземлена, называет следующий шаг ритуала.
#[test]
fn a_commit_of_an_unlanded_work_points_at_land() {
    let repo = planned_repo("contract-commit-next");
    repo.write("new.txt", "new\n");
    let run = commit(
        &repo,
        &format!("[FIX](cli): правка\n\n{BASED}"),
        &["new.txt"],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    assert_ends_with_verdict(&run);
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
    assert_eq!(
        lines(&run)[lines(&run).len() - 2],
        "next: cargo dacc work land w-001",
        "{}",
        run.output()
    );
}

/// Приземление называет следующий шаг: пока в срезе есть незавершённая работа —
/// `work next`, а когда все завершены — закрытие среза. `work next` и закрытие
/// среза тоже заканчиваются вердиктом.
#[test]
fn landing_and_closing_name_the_next_step_of_the_ritual() {
    let repo = planned_repo("contract-land-next");
    ignore_probe_build(&repo);
    minimal_crate(&repo);
    repo.commit_work("[CHORE](cli): минимальный крейт", "w-001");
    let first = repo.tool(&["work", "land", "w-001"]);
    assert_ok(&first);
    assert_eq!(
        lines(&first)[lines(&first).len() - 2],
        "next: cargo dacc work next",
        "{}",
        first.output()
    );

    // Срез ещё не закрывается: отказ называет, что делать с незавершённой работой.
    let early = repo.tool(&["slice", "close", "s-001"]);
    assert_eq!(early.code, 1, "{}", early.output());
    assert_ends_with_verdict(&early);
    assert!(
        early.verdict().starts_with("WORK REFUSED: "),
        "{}",
        early.output()
    );
    assert!(
        early.verdict().ends_with("[slice-unfinished]"),
        "{}",
        early.output()
    );
    assert!(
        early.stdout.contains("fix: cargo dacc work land w-002"),
        "{}",
        early.output()
    );

    repo.write("second.txt", "second\n");
    repo.commit_work("[FIX](cli): вторая", "w-002");
    let second = repo.tool(&["work", "land", "w-002"]);
    assert_ok(&second);
    assert_eq!(
        lines(&second)[lines(&second).len() - 2],
        "next: cargo dacc slice close s-001",
        "{}",
        second.output()
    );
    // Срез закрывается: нет ни инварианта, ни исполнителя контракта — отказ
    // законен, но и он заканчивается вердиктом.
    let closed = repo.tool(&["slice", "close", "s-001"]);
    assert_ends_with_verdict(&closed);
}

/// Допуск работы называет, что делать с ней дальше, и заканчивается вердиктом.
#[test]
fn work_next_ends_with_the_verdict_after_its_answer() {
    let repo = planned_repo("contract-work-next");
    let run = repo.tool(&["work", "next"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_ends_with_verdict(&run);
    assert!(run.stdout.contains("work w-001 taken"), "{}", run.output());
    assert!(
        position(&run, "work w-001 taken") < position(&run, "COMMIT OK "),
        "{}",
        run.output()
    );
    let next = lines(&run)[position(&run, "next: ")];
    assert!(
        next.contains("w-001") && next.contains("cargo dacc work land w-001"),
        "{next}"
    );

    // Лимит исчерпан: отказ называет, что приземлить.
    let second = repo.tool(&["work", "next"]);
    assert_eq!(second.code, 1, "{}", second.output());
    assert_ends_with_verdict(&second);
    assert!(
        second.verdict().ends_with("[wip-limit]"),
        "{}",
        second.output()
    );
    assert!(
        second.stdout.contains("fix: cargo dacc work land w-001\n"),
        "{}",
        second.output()
    );
}

/// Калитка заканчивается вердиктом и называет исправление до него.
#[test]
fn the_gate_prints_the_fix_before_its_verdict() {
    let repo = TempRepo::new("contract-gate-direct");
    repo.write("AGENTS.md", "# Agent directives\n\nстарое\n");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_ends_with_verdict(&run);
    assert!(
        run.verdict().starts_with("GATE FAIL: directives"),
        "{}",
        run.output()
    );
    assert_eq!(
        lines(&run)[lines(&run).len() - 2],
        "fix: cargo dacc emit all, and name the regenerated file among the commit paths",
        "{}",
        run.output()
    );
}

/// Журнал с остатками прерванного запуска: исправление — точная команда git.
#[test]
fn a_dirty_journal_names_the_checkout() {
    let repo = planned_repo("contract-journal-dirty");
    assert_eq!(repo.tool(&["work", "next"]).code, 0);
    let journal = std::fs::read_to_string(repo.path("doc/journal.toml")).expect("журнал записан");
    repo.write(
        "doc/journal.toml",
        &format!("{journal}# остатки прерванного запуска\n"),
    );
    let run = repo.tool(&["work", "drop", "w-001", "--reason", "x"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_ends_with_verdict(&run);
    assert!(
        run.verdict().ends_with("[journal-dirty]"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout
            .contains("fix: git checkout -- doc/journal.toml\n"),
        "{}",
        run.output()
    );
}
