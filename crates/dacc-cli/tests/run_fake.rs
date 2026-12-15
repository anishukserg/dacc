//! Запуск cargo командой `cargo dacc run` на подставном cargo (решение 73,
//! работа w-dacc-run): точный argv без оболочки, гигиена окружения, код выхода
//! решает cargo, смерть по сигналу, провал без причины в digest и отказ запуска,
//! когда каталог сборки назвать нечем.
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::wildcard_enum_match_arm,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]

mod common;

use common::fake_cargo::FakeCargo;
use common::json::{parse, Json};
use common::TempRepo;
use std::fs;

fn setup(name: &str) -> (TempRepo, FakeCargo) {
    let repo = TempRepo::new(name);
    let fake = FakeCargo::new(&repo);
    (repo, fake)
}

#[test]
fn cargo_gets_separate_words_with_the_json_right_after_the_verb() {
    let (repo, fake) = setup("run-fake-argv");
    // Слова с пробелом и знаками оболочки доходят неизменными: оболочки нет.
    let run = fake.tool(
        &repo.root,
        &[
            "run",
            "clippy",
            "--all-targets",
            "-p",
            "a b",
            "$(touch pwned)",
            "x;y",
            "*",
            "--",
            "-D",
            "warnings",
        ],
        "ok",
        &[],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        fake.args(),
        [
            "clippy",
            "--message-format=json",
            "--all-targets",
            "-p",
            "a b",
            "$(touch pwned)",
            "x;y",
            "*",
            "--",
            "-D",
            "warnings",
        ]
    );
    assert!(!repo.path("pwned").exists());
    // cargo идёт в каталоге вызова: так он находит дерево.
    let cwd = fs::canonicalize(&repo.root).expect("каталог сценария");
    assert_eq!(
        fake.record().last().map(String::as_str),
        Some(format!("cwd={}", cwd.display()).as_str())
    );
}

#[test]
fn the_child_environment_is_the_trees_not_the_hooks() {
    let (repo, fake) = setup("run-fake-env");
    let run = fake.tool(
        &repo.root,
        &["run", "check"],
        "ok",
        &[
            ("GIT_DIR", "/nonexistent/git-dir"),
            ("GIT_INDEX_FILE", "/nonexistent/index"),
            ("RUSTUP_TOOLCHAIN", "bogus-toolchain"),
        ],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    // Переменные хука и rustup родителя не текут в cargo дерева; загрузка
    // тулчейна внутри прогона запрещена; каталог сборки не навязан.
    assert_eq!(fake.env("GIT_DIR"), "unset");
    assert_eq!(fake.env("GIT_INDEX_FILE"), "unset");
    assert_eq!(fake.env("RUSTUP_TOOLCHAIN"), "unset");
    assert_eq!(fake.env("RUSTUP_AUTO_INSTALL"), "0");
    assert_eq!(fake.env("CARGO_TARGET_DIR"), "unset");
}

#[test]
fn the_target_directory_of_the_environment_is_respected_not_overridden() {
    let (repo, fake) = setup("run-fake-env-target");
    let run = fake.tool(
        &repo.root,
        &["run", "check"],
        "ok",
        &[("CARGO_TARGET_DIR", "/somewhere/else")],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(fake.env("CARGO_TARGET_DIR"), "/somewhere/else");
}

#[test]
fn the_exit_code_is_cargos_and_a_failure_without_a_diagnostic_shows_the_log_tail() {
    let (repo, fake) = setup("run-fake-exit");
    let run = fake.tool(&repo.root, &["run", "test"], "exit3", &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "RUN FAILED test (cargo code 3)",
        "{}",
        run.output()
    );
    // Digest нечего сказать: строки журнала показаны, причина не потеряна.
    assert!(
        run.stdout
            .contains("something broke and nobody can say what"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("line to stderr"), "{}", run.output());
    let log = fake.logs().pop().expect("журнал");
    assert!(
        run.stdout.contains(&format!("source: {}", log.display())),
        "{}",
        run.output()
    );
}

#[test]
fn death_by_a_signal_is_a_failure_named_signal() {
    let (repo, fake) = setup("run-fake-signal");
    let run = fake.tool(&repo.root, &["run", "build"], "signal", &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "RUN FAILED build (signal)",
        "{}",
        run.output()
    );
    // Журнал сохранён и назван и здесь.
    assert!(run.stdout.contains("line to stdout"), "{}", run.output());
    assert_eq!(fake.logs().len(), 1);
}

#[test]
fn the_log_holds_both_streams_of_cargo() {
    let (repo, fake) = setup("run-fake-streams");
    let run = fake.tool(&repo.root, &["run", "doc"], "ok", &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    let logs = fake.logs();
    assert_eq!(logs.len(), 1);
    let text = fs::read_to_string(&logs[0]).expect("журнал");
    assert!(text.contains("line to stdout"), "{text}");
    assert!(text.contains("line to stderr"), "{text}");
}

#[test]
fn without_a_cargo_tree_the_run_is_refused_and_cargo_does_not_start() {
    let (repo, fake) = setup("run-fake-no-tree");
    let run = fake.tool(&repo.root, &["run", "test"], "no-tree", &[]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(run.stdout.contains("run-no-cargo-tree"), "{}", run.output());
    assert!(run.stdout.contains("could not find"), "{}", run.output());
    assert!(run.verdict().starts_with("RUN REFUSED"), "{}", run.output());
    assert!(fake.record().is_empty(), "cargo test запускался");
    assert!(fake.logs().is_empty());
    // Ответ cargo metadata, который не JSON, — то же.
    let garbled = fake.tool(&repo.root, &["run", "test"], "bad-json", &[]);
    assert_eq!(garbled.code, 2, "{}", garbled.output());
    assert!(
        garbled.stdout.contains("run-no-cargo-tree"),
        "{}",
        garbled.output()
    );
}

#[test]
fn the_manifest_path_of_the_user_reaches_cargo_metadata_too() {
    let (repo, fake) = setup("run-fake-manifest");
    let plain = fake.tool(&repo.root, &["run", "check"], "ok", &[]);
    assert_eq!(plain.code, 0, "{}", plain.output());
    assert_eq!(
        fake.metadata_args(),
        ["metadata", "--no-deps", "--format-version", "1"]
    );
    let spaced = fake.tool(
        &repo.root,
        &["run", "check", "--manifest-path", "sub/Cargo.toml"],
        "ok",
        &[],
    );
    assert_eq!(spaced.code, 0, "{}", spaced.output());
    assert_eq!(
        fake.metadata_args(),
        [
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--manifest-path",
            "sub/Cargo.toml"
        ]
    );
    assert_eq!(
        fake.args(),
        [
            "check",
            "--message-format=json",
            "--manifest-path",
            "sub/Cargo.toml"
        ]
    );
    let joined = fake.tool(
        &repo.root,
        &["run", "check", "--manifest-path=sub/Cargo.toml"],
        "ok",
        &[],
    );
    assert_eq!(joined.code, 0, "{}", joined.output());
    assert_eq!(
        fake.metadata_args(),
        [
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--manifest-path",
            "sub/Cargo.toml"
        ]
    );
}

#[test]
fn json_carries_the_cargo_code_the_log_and_the_tail() {
    let (repo, fake) = setup("run-fake-json");
    let failed = fake.tool(
        &repo.root,
        &["run", "test", "--format", "json"],
        "exit3",
        &[],
    );
    assert_eq!(failed.code, 1, "{}", failed.output());
    let outcome = parse(failed.verdict());
    assert_eq!(outcome.get("schema").text(), "dacc-outcome");
    assert_eq!(outcome.get("command").text(), "run");
    assert_eq!(outcome.get("verdict").text(), "FAIL");
    assert_eq!(outcome.get("code").text(), "run-failed");
    let data = outcome.get("data");
    assert_eq!(data.get("verb").text(), "test");
    assert_eq!(number_or_null(data.get("cargo_code")), "3");
    let log = fake.logs().pop().expect("журнал");
    assert_eq!(data.get("log").text(), log.display().to_string());
    assert_eq!(
        data.get("digest").get("source").text(),
        log.display().to_string()
    );
    let tail = data.get("tail").list();
    assert!(
        tail.iter()
            .any(|line| line.text() == "something broke and nobody can say what"),
        "{tail:?}"
    );
    // Сигнал: код cargo пуст.
    let killed = fake.tool(
        &repo.root,
        &["run", "build", "--format", "json"],
        "signal",
        &[],
    );
    assert_eq!(killed.code, 1, "{}", killed.output());
    let data = parse(killed.verdict());
    assert_eq!(number_or_null(data.get("data").get("cargo_code")), "null");
}

/// Число или null одним текстом: `3` либо `null`.
fn number_or_null(value: &Json) -> String {
    match value {
        Json::Number(text) => text.clone(),
        Json::Null => "null".to_owned(),
        other => panic!("{other:?} не число и не null"),
    }
}
