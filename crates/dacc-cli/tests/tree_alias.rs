//! Алиас `cargo dacc` дерева (работа w-dacc-alias): в дереве DACC инструмент
//! зовётся алиасом `.cargo/config.toml`, а не глобально установленным
//! бинарём — один глобальный `cargo-dacc` служит другим проектам с их
//! закреплёнными версиями, и установка из этого дерева сломала бы их. Хуки
//! зовут инструмент прямым путём `cargo run --manifest-path`: они сами выбирают
//! каталог сборки и не зависят от алиаса. Тест читает файлы репозитория как
//! текст: исход держится исполнителем, а не памятью ревью.
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use std::fs;
use std::path::Path;

/// Файл корня репозитория как текст.
fn root_file(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Строки без комментариев и пустых: правило касается исполняемого, а не прозы.
fn code_lines(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

#[test]
fn the_tree_gives_the_tool_an_alias_that_needs_no_global_install() {
    let config = root_file(".cargo/config.toml");
    let lines = code_lines(&config);
    assert!(
        lines.contains(&"[alias]"),
        "в .cargo/config.toml нет раздела [alias]: {lines:?}"
    );
    // `--locked` держит Cargo.lock дерева, `-p dacc-cli` собирает инструмент
    // этого дерева, а не установленный в PATH.
    assert!(
        lines.contains(&r#"dacc = "run -q --locked -p dacc-cli --""#),
        "алиас dacc не тот, что обещает работа: {lines:?}"
    );
}

#[test]
fn hooks_call_the_tool_by_a_direct_path_not_through_the_alias() {
    for hook in ["commit-msg", "pre-commit"] {
        let text = root_file(&format!(".githooks/{hook}"));
        let lines = code_lines(&text);
        let direct = format!("-p dacc-cli -- hook {hook}");
        assert!(
            lines.iter().any(|line| line.contains("cargo run")
                && line.contains("--manifest-path")
                && line.contains(&direct)),
            "хук {hook} не зовёт инструмент прямым `cargo run --manifest-path`: {lines:?}"
        );
        assert!(
            !lines.iter().any(|line| line.contains("cargo dacc")),
            "хук {hook} зовёт инструмент через алиас: {lines:?}"
        );
    }
}

/// pre-push не зовёт cargo вовсе (ADR-2026-083): сборка при открытом
/// соединении рвала его. Он читает вердикты `cargo dacc push-check`; слова
/// `cargo` в его строках остаются только в тексте отказа.
#[test]
fn the_pre_push_hook_runs_without_cargo() {
    let text = root_file(".githooks/pre-push");
    let lines = code_lines(&text);
    let calls: Vec<&&str> = lines
        .iter()
        .filter(|line| !line.starts_with("echo") && line.contains("cargo"))
        .collect();
    assert!(calls.is_empty(), "pre-push зовёт cargo: {calls:?}");
    assert!(
        lines.iter().any(|line| line.contains("dacc-push-verdicts")),
        "pre-push не читает вердикты push-check: {lines:?}"
    );
}
