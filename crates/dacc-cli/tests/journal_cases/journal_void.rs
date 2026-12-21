//! Компенсация в журнале (работа w-journal-void, ADR-2026-057): после слияния
//! двух веток в журнале два `started` одной работы — свёртка нарушена, а файл
//! только дописывается. `cargo dacc journal void` дописывает событие `void`,
//! которое исключает повтор из свёртки; команда — только ремонт и требует
//! право приземления.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;

use common::TempRepo;
use std::fs;

const JOURNAL: &str = "doc/journal.toml";

/// Событие `started` работы w-001 в заданную секунду.
fn started(second: u32) -> String {
    format!(
        "[[events]]\nevent = \"started\"\nwork = \"w-001\"\nat = \"2026-10-09T09:00:{second:02}Z\"\n"
    )
}

/// Событие `closed` среза s-001 в заданную секунду.
fn closed(second: u32) -> String {
    format!(
        "[[events]]\nevent = \"closed\"\nslice = \"s-001\"\nat = \"2026-10-09T09:01:{second:02}Z\"\n"
    )
}

/// Репозиторий с планом, профилями допуска и закоммиченным журналом `journal`.
fn repo_with(name: &str, journal: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli, Work],\n}\n",
    );
    repo.write(
        "doc/slice/s-001.rs",
        "dacc_work::slice!(1,\n    title: NonEmptyStr::new(\"Первый срез\"),\n    specification: crate::rfc::rfc_001,\n);\n",
    );
    repo.write(
        "doc/work/w-001.rs",
        "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"Первая работа\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
    );
    repo.write(
        "doc/admission/a-limited.rs",
        "dacc_work::admission!(\"a-limited\",\n    identity: Identity::Human { name: NonEmptyStr::new(\"человек\") },\n    rights: Rights { authorship: true, landing: false, irreversible: false },\n);\n",
    );
    repo.write(
        "doc/admission/a-full.rs",
        "dacc_work::admission!(\"a-full\",\n    identity: Identity::Human { name: NonEmptyStr::new(\"сопровождающий\") },\n    rights: Rights { authorship: true, landing: true, irreversible: true },\n);\n",
    );
    repo.write("doc/journal/README.md", "журнал\n");
    repo.write(JOURNAL, journal);
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    repo.commit_work("[CHORE](cli): база", "w-001");
    repo.set_executor("a-full");
    repo
}

fn journal_text(repo: &TempRepo) -> String {
    fs::read_to_string(repo.path(JOURNAL)).expect("журнал читается")
}

/// Повтор `started` после слияния ломает свёртку; `journal void` дописывает
/// отмену повтора, и свёртка проходит. Прежнее содержимое файла — префикс
/// нового: журнал не переписан.
#[test]
fn void_repairs_a_duplicate_start_by_appending() {
    let before = format!("{}{}", started(0), started(5));
    let repo = repo_with("void-repairs", &before);

    let broken = repo.tool(&["work", "state"]);
    assert_ne!(broken.code, 0, "{}", broken.output());
    assert!(
        broken.stdout.contains("already started"),
        "{}",
        broken.output()
    );
    assert!(
        broken.stdout.contains("journal-not-folding"),
        "{}",
        broken.output()
    );

    let run = repo.tool(&[
        "journal",
        "void",
        "journal.toml#1",
        "--reason",
        "двойной захват после слияния",
    ]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());

    let after = journal_text(&repo);
    assert!(
        after.starts_with(&before),
        "прежний журнал не префикс нового: {after}"
    );
    assert!(after.contains("event = \"void\""), "{after}");
    assert!(after.contains("voids = \"journal.toml#1\""), "{after}");
    assert!(
        after.contains("reason = \"двойной захват после слияния\""),
        "{after}"
    );

    let state = repo.tool(&["work", "state"]);
    assert_eq!(state.code, 0, "{}", state.output());
    assert!(
        state.stdout.contains("w-001  started"),
        "{}",
        state.output()
    );
    assert!(
        repo.git(&["status", "--porcelain"]).trim().is_empty(),
        "отмена закоммичена"
    );
    let body = repo.git(&["log", "-1", "--format=%B"]);
    assert!(body.contains("Dacc-Work: w-001"), "{body}");
}

/// Чистую свёртку чинить нечем: отмена здорового события — не ремонт.
#[test]
fn void_refuses_when_the_fold_is_clean() {
    let before = started(0);
    let repo = repo_with("void-clean", &before);

    let run = repo.tool(&["journal", "void", "journal.toml#0", "--reason", "зря"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("void-not-a-repair"), "{}", run.output());
    assert_eq!(journal_text(&repo), before);
}

/// Отмена, после которой свёртка всё ещё нарушена, не ремонт: журнал не
/// меняется. Здесь отменяется не тот повтор — срез закрыт дважды.
#[test]
fn void_refuses_when_the_fold_stays_broken() {
    let before = format!("{}{}{}{}", started(0), started(5), closed(0), closed(7));
    let repo = repo_with("void-stays-broken", &before);

    let run = repo.tool(&["journal", "void", "journal.toml#1", "--reason", "часть"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("void-does-not-repair"),
        "{}",
        run.output()
    );
    assert_eq!(journal_text(&repo), before);

    // Обе отмены вместе чинят свёртку: несколько void в одной транзакции.
    let both = repo.tool(&[
        "journal",
        "void",
        "journal.toml#1",
        "journal.toml#3",
        "--reason",
        "повторы после слияния",
    ]);
    assert_eq!(both.code, 0, "{}", both.output());
    let after = journal_text(&repo);
    assert!(after.starts_with(&before), "{after}");
    assert_eq!(after.matches("event = \"void\"").count(), 2, "{after}");
    let state = repo.tool(&["work", "state"]);
    assert_eq!(state.code, 0, "{}", state.output());
}

/// Отмена только ремонт для каждой позиции: здоровое приземление, названное
/// вместе с повтором, не нужно ремонту, и команда отказывает, называя его.
#[test]
fn void_refuses_an_event_the_repair_does_not_need() {
    let tree = "a".repeat(40);
    let commit = "b".repeat(40);
    let gate = format!(
        "[[events]]\nevent = \"gate\"\nwork = \"w-001\"\nat = \"2026-10-09T09:00:10Z\"\ngate = \"commit\"\ntree = \"{tree}\"\nverdict = \"GATE OK\"\n"
    );
    let landed = format!(
        "[[events]]\nevent = \"landed\"\nwork = \"w-001\"\nat = \"2026-10-09T09:00:20Z\"\ncommit = \"{commit}\"\ntree = \"{tree}\"\n"
    );
    // 0 started, 1 повтор started, 2 gate, 3 landed.
    let before = format!("{}{}{gate}{landed}", started(0), started(5));
    let repo = repo_with("void-minimal", &before);

    let run = repo.tool(&[
        "journal",
        "void",
        "journal.toml#1",
        "journal.toml#3",
        "--reason",
        "лишнее",
    ]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("void-not-necessary"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("journal.toml#3"), "{}", run.output());
    assert!(!run.stdout.contains("journal.toml#1,"), "{}", run.output());
    assert_eq!(journal_text(&repo), before);

    // Один повтор без лишнего — ремонт.
    let run = repo.tool(&["journal", "void", "journal.toml#1", "--reason", "повтор"]);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Позиция, которой нет в журнале, называется отказом, а не молчанием.
#[test]
fn void_refuses_an_unknown_position() {
    let before = format!("{}{}", started(0), started(5));
    let repo = repo_with("void-unknown", &before);

    let run = repo.tool(&["journal", "void", "journal.toml#9", "--reason", "нет"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("void-unknown-position"),
        "{}",
        run.output()
    );
    assert_eq!(journal_text(&repo), before);
}

/// Отмена требует причину и позицию вида `journal.toml#N`.
#[test]
fn void_requires_a_reason_and_a_well_formed_position() {
    let before = format!("{}{}", started(0), started(5));
    let repo = repo_with("void-usage", &before);

    let no_reason = repo.tool(&["journal", "void", "journal.toml#1"]);
    assert_eq!(no_reason.code, 2, "{}", no_reason.output());
    assert!(
        no_reason.stdout.contains("reason-required"),
        "{}",
        no_reason.output()
    );

    let bad = repo.tool(&["journal", "void", "w-001", "--reason", "x"]);
    assert_eq!(bad.code, 2, "{}", bad.output());
    assert!(bad.stdout.contains("void-position"), "{}", bad.output());
    assert_eq!(journal_text(&repo), before);
}

/// Отмена — право приземления: профиль без права и незаявленный профиль
/// получают отказ, журнал не меняется.
#[test]
fn void_requires_the_landing_right() {
    let before = format!("{}{}", started(0), started(5));
    let repo = repo_with("void-right", &before);
    let args = ["journal", "void", "journal.toml#1", "--reason", "повтор"];

    let limited = repo.tool_env(&args, &[("DACC_EXECUTOR", "a-limited")]);
    assert_eq!(limited.code, 1, "{}", limited.output());
    assert!(
        limited.stdout.contains("landing-denied"),
        "{}",
        limited.output()
    );
    assert!(limited.stdout.contains("a-limited"), "{}", limited.output());

    let undeclared = clean_run(&repo, &args);
    assert_eq!(undeclared.code, 1, "{}", undeclared.output());
    assert!(
        undeclared.stdout.contains("landing-denied"),
        "{}",
        undeclared.output()
    );
    assert_eq!(journal_text(&repo), before);
}

/// Запуск без профиля: у ребёнка снята переменная `DACC_EXECUTOR`.
fn clean_run(repo: &TempRepo, args: &[&str]) -> common::Run {
    let mut command = common::clean(common::BIN);
    let output = command
        .current_dir(&repo.root)
        .args(args)
        .output()
        .expect("инструмент не запустился");
    common::Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}
