//! `cargo dacc --version` и `cargo dacc version` (работа w-trial-refusals): первая строка называет
//! инструмент, вторая — `dacc-work` дерева и отношение к инструменту. Вопрос о версии не падает:
//! даже когда сверка дерева отказала, код выхода нулевой, а отказ входит в ответ его текстом.
//! Команда работает вне репозитория.
//!
//! Версию инструмента подменяет `DACC_TEST_TOOL_VERSION` (отладочная сборка, как в
//! `tool_tree_compat`): дерево старше или новее инструмента получается без второго бинаря.
//!
//! Чего тест не доказывает: что `cargo dacc` как внешняя подкоманда cargo передаёт `--version`
//! бинарю (проверен запуск `cargo dacc --version` вручную, см. отчёт работы).
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 3 места на 2026-12-15")]

use crate::common;

use common::{tool_at, Run, TempRepo};
use std::fs;
use std::path::PathBuf;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Версия на минор новее версии пакета.
fn newer() -> String {
    let mut parts = VERSION
        .split('.')
        .map(|part| part.parse::<u64>().expect("часть версии — число"));
    let (major, minor) = (
        parts.next().expect("в версии есть major"),
        parts.next().expect("в версии есть minor"),
    );
    format!("{major}.{}.0", minor + 1)
}

/// `Cargo.lock`, закрепляющий `dacc-work`.
fn lock(version: &str) -> String {
    format!("version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"{version}\"\n")
}

/// Дерево с закреплением `pin`.
fn tree(name: &str, pin: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("Cargo.lock", &lock(pin));
    repo
}

fn ask(repo: &TempRepo, words: &[&str], tool: &str) -> Run {
    repo.tool_env(words, &[("DACC_TEST_TOOL_VERSION", tool)])
}

fn second_line(run: &Run) -> String {
    run.stdout.lines().nth(1).unwrap_or_default().to_owned()
}

/// Каталог вне любого репозитория: чистый каталог в системном каталоге временных файлов.
fn outside(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "dacc-cli-trial-version-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("каталог");
    dir
}

/// Вне репозитория остаётся одна строка с версией инструмента, обеими записями команды.
#[test]
fn outside_a_repository_one_line_names_the_tool() {
    let dir = outside("plain");
    for words in [["--version"], ["version"]] {
        let run = tool_at(&dir, &words, &[]);
        assert_eq!(run.code, 0, "{words:?}: {}", run.output());
        assert_eq!(run.stdout, format!("cargo-dacc {VERSION}\n"), "{words:?}");
    }
    let _ = fs::remove_dir_all(&dir);
}

/// Равное закрепление: вторая строка называет `dacc-work` дерева и что версии равны.
#[test]
fn an_equal_pin_is_named_as_the_same_as_the_tool() {
    let repo = tree("trial-version-same", VERSION);
    let run = ask(&repo, &["--version"], VERSION);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        run.stdout,
        format!(
            "cargo-dacc {VERSION}\ndacc-work {VERSION} pinned by the tree: the same as the tool\n"
        )
    );
}

/// Дерево старше инструмента: порождённое ведёт закрепление.
#[test]
fn an_older_tree_says_the_pin_leads_the_generated_files() {
    let repo = tree("trial-version-older", VERSION);
    let tool = newer();
    let run = ask(&repo, &["version"], &tool);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        run.stdout.lines().next(),
        Some(format!("cargo-dacc {tool}").as_str())
    );
    assert_eq!(
        second_line(&run),
        format!(
            "dacc-work {VERSION} pinned by the tree: older than the tool; the generated files follow the pinned version"
        )
    );
}

/// Отказ сверки входит в ответ его текстом, а код выхода нулевой.
#[test]
fn a_refused_check_is_answered_with_its_text_and_exit_zero() {
    let pin = newer();
    let repo = tree("trial-version-refused", &pin);
    let run = ask(&repo, &["--version"], VERSION);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        second_line(&run),
        format!(
            "dacc-work {pin} pinned by the tree: refused: the tool runs {VERSION}, the tree pins dacc-work {pin}: the tree is newer than the tool — install cargo-dacc {pin} or newer of the same major"
        )
    );
}

/// Дерево без закрепления `dacc-work` даёт одну строку.
#[test]
fn a_tree_without_a_pin_has_one_line() {
    let repo = TempRepo::new("trial-version-no-pin");
    repo.write(
        "Cargo.lock",
        "version = 4\n\n[[package]]\nname = \"proj\"\nversion = \"0.1.0\"\n",
    );
    let run = ask(&repo, &["version"], VERSION);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run.stdout, format!("cargo-dacc {VERSION}\n"));
}

/// Машинный ответ: инструмент, закрепление и отношение; у отказа — текст.
#[test]
fn json_names_the_tool_the_pin_and_the_relation() {
    let pin = newer();
    let repo = tree("trial-version-json", &pin);
    let run = ask(&repo, &["--version", "--format", "json"], VERSION);
    assert_eq!(run.code, 0, "{}", run.output());
    for part in [
        "\"schema\": \"dacc-version\"".to_owned(),
        format!("\"tool\": \"{VERSION}\""),
        format!("\"pin\": \"{pin}\""),
        "\"relation\": \"refused\"".to_owned(),
        "the tree is newer than the tool".to_owned(),
    ] {
        assert!(run.stdout.contains(&part), "{part}: {}", run.output());
    }
    let same = tree("trial-version-json-same", VERSION);
    let run = ask(&same, &["version", "--format", "json"], VERSION);
    assert!(
        run.stdout.contains("\"relation\": \"same\""),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("\"note\": null"), "{}", run.output());
    let outside = outside("json");
    let run = tool_at(&outside, &["version", "--format", "json"], &[]);
    assert!(run.stdout.contains("\"tree\": null"), "{}", run.output());
    let _ = fs::remove_dir_all(&outside);
}

/// `--version` — синоним команды, а не флаг прочих: у них он по-прежнему неизвестный аргумент,
/// а `version` стоит в таблице команд.
#[test]
fn the_flag_is_a_synonym_of_version_only() {
    let repo = tree("trial-version-synonym", VERSION);
    let run = repo.tool(&["status", "--version"]);
    assert_ne!(run.code, 0, "{}", run.output());
    assert!(
        run.output().contains("unknown argument --version"),
        "{}",
        run.output()
    );
    let help = repo.tool(&["help", "--format", "json"]);
    assert!(
        help.stdout.contains("\"command\": \"version\""),
        "{}",
        help.output()
    );
}
