//! Долг линтов — ручка ослабления (стандарт линтов портфеля, работа
//! w-lints-standard). Исключения линтов в корнях целей — долг, и число таких
//! строк только уменьшается: строки с меткой долга и строки внутренних
//! атрибутов `#![expect(` и `#![cfg_attr(` (корневое исключение с другой
//! причиной — тот же обход, только без метки). Считает `git grep -c` по ревизии,
//! без своего разбора Rust: проверка защищает от небрежности, а не от умысла.
//!
//! Рост любого из двух чисел — ручка: `lint debt grew (N → M)` и
//! `root expects grew (N → M)`. Уменьшение и равенство свободны. Ручка включена,
//! когда в родителе уже есть раздел `[workspace.lints.clippy]`: до его ввода
//! долгу не с чем сравниваться, и коммиты, которые его заводят, ужесточают.
//! Записи реестра (`doc/`) не считаются: они пишут о долге прозой.

use super::Sides;
use crate::git;
use std::path::Path;

/// Метка долга в причине исключения. Собрана из частей, чтобы строка самого
/// инструмента не попадала в счёт.
const LABEL: &str = concat!("LINT", "-DEBT");

/// Корневой внутренний атрибут: начало `#![expect(` или `#![cfg_attr(` в строке.
const ROOT_EXPECT: &str = r"^[[:space:]]*#!\[(expect\(|cfg_attr\()";

/// Раздел манифеста, с которого ручка действует.
const ARMED: &str = r"^\[workspace\.lints\.clippy\]";

/// Что считается: файлы Rust вне записей реестра.
const SCOPE: [&str; 3] = ["--", "*.rs", ":(exclude)doc"];

/// Ручки роста: пусто — оба числа не выросли или ручка ещё не включена.
pub(super) fn knobs(sides: &Sides, changed: &[String]) -> Result<Vec<String>, String> {
    if !changed
        .iter()
        .any(|path| path.ends_with(".rs") && !path.starts_with("doc/"))
    {
        return Ok(Vec::new());
    }
    if !has_match(sides.dir, sides.parent, ARMED, &["--", "Cargo.toml"])? {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for (name, pattern) in [("lint debt", LABEL), ("root expects", ROOT_EXPECT)] {
        let was = count(sides.dir, sides.parent, pattern)?;
        let now = count(sides.dir, sides.now, pattern)?;
        if now > was {
            out.push(format!("{name} grew ({was} → {now})"));
        }
    }
    Ok(out)
}

/// Есть ли в `tree` (пустая строка — индекс) строка по шаблону.
fn has_match(dir: &Path, tree: &str, pattern: &str, scope: &[&str]) -> Result<bool, String> {
    Ok(grep(dir, tree, pattern, scope)?.is_some_and(|out| !out.trim().is_empty()))
}

/// Число строк по шаблону во всех файлах охвата `tree`.
fn count(dir: &Path, tree: &str, pattern: &str) -> Result<usize, String> {
    let out = grep(dir, tree, pattern, &SCOPE)?.unwrap_or_default();
    Ok(sum(&out))
}

/// Сумма по ответу `git grep -c`: строки вида `[ревизия:]путь:число`.
fn sum(output: &str) -> usize {
    output
        .lines()
        .filter_map(|line| line.rsplit_once(':'))
        .filter_map(|(_, number)| number.trim().parse::<usize>().ok())
        .sum()
}

/// `git grep -c -E` по ревизии или по индексу; `None` — совпадений нет (код 1 у git).
fn grep(dir: &Path, tree: &str, pattern: &str, scope: &[&str]) -> Result<Option<String>, String> {
    let mut command = git::command(dir);
    command.args(["grep", "-c", "-E", "-e", pattern]);
    if tree.is_empty() {
        command.arg("--cached");
    } else {
        command.arg(tree);
    }
    command.args(scope);
    let out = command
        .output()
        .map_err(|error| format!("git grep did not start: {error}"))?;
    match out.status.code() {
        Some(0) => Ok(Some(String::from_utf8_lossy(&out.stdout).into_owned())),
        Some(1) => Ok(None),
        other => Err(format!(
            "git grep failed ({other:?}): {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_sum_over_files_of_a_revision_and_of_the_index() {
        assert_eq!(sum("HEAD:src/a.rs:3\nHEAD:src/b.rs:12\n"), 15);
        assert_eq!(sum("src/a.rs:2\n"), 2);
        assert_eq!(sum(""), 0);
        assert_eq!(sum("HEAD:odd name: with colon.rs:4\n"), 4);
    }

    #[test]
    fn the_label_pattern_is_not_written_whole_in_this_file() {
        assert_eq!(LABEL.len(), 9);
        assert!(LABEL.starts_with("LINT-"));
    }
}
