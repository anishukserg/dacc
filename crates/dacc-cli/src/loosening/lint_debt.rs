//! Долг линтов — ручка ослабления (стандарт линтов портфеля, работа
//! w-lints-standard). Исключения линтов в корнях целей — долг, и число таких
//! строк только уменьшается: строки с меткой долга и строки внутренних
//! атрибутов `#![expect(`, `#![allow(` и `#![cfg_attr(` (корневое исключение с
//! другой причиной или молчаливый `allow`, которого `allow_attributes` не ловит, —
//! тот же обход, только без метки). Считает `git grep -c` по ревизии, без своего
//! разбора Rust: проверка защищает от небрежности, а не от умысла.
//!
//! Рост любого из двух чисел — ручка: `lint debt grew (N → M)` и
//! `root lint attributes grew (N → M)`. Уменьшение и равенство свободны. Ручка
//! включена, когда в родителе уже заданы линты clippy в манифесте вне каталога реестра, в
//! любой записи TOML — таблицей `[workspace.lints.clippy]` или `[lints.clippy]`, точечным
//! ключом `clippy.all = …` и `clippy = { … }` под `[lints]`, ключом корня `lints.clippy.…`
//! (искомые строки ищет `git grep`, без разбора TOML; лишнее включение только строже; допустимы
//! отступ, пробелы в скобках и у точек заголовка и первый сегмент `"clippy"` или `'clippy'` в
//! кавычках; НЕ распознаются записи с кавычками внутри пути — `lints."clippy"`, `"lints".clippy`
//! и подобные): до введения линтов
//! долгу не с чем сравниваться, и коммиты, которые их заводят, ужесточают.
//! Ненулевой счёт ручку не включает: внутренние `allow` есть почти везде.
//! Каталог реестра (`doc` из настройки) не считается ни в числах, ни в условии:
//! записи пишут о долге прозой, а `dacc init` держит там свой манифест.

use super::Sides;
use crate::git;
use std::path::Path;

/// Метка долга в причине исключения. Собрана из частей, чтобы строка самого
/// инструмента не попадала в счёт.
const LABEL: &str = concat!("LINT", "-DEBT");

/// Корневой внутренний атрибут: начало `#![expect(`, `#![allow(` или `#![cfg_attr(` в строке.
const ROOT_ATTR: &str = r"^[[:space:]]*#!\[(expect|allow|cfg_attr)\(";

/// Линты clippy в манифесте в любой записи: заголовок таблицы (`[workspace.lints.clippy]`,
/// `[lints.clippy]`, `[lints.clippy.<имя>]`), ключ `clippy.<имя> = …` или `clippy = { … }` под
/// `[lints]` / `[workspace.lints]`, ключ с началом `lints.clippy.` или `workspace.lints.clippy.`.
/// Допустимы отступ, пробелы в скобках и у точек, первый сегмент `clippy` в кавычках; кавычки в
/// других местах пути не распознаются. Шаблон шире разбора TOML: строка `clippy = …` в чужой таблице включит ручку зря, а это строже.
const ARMED: &str = r#"^[[:space:]]*(\[[[:space:]]*(workspace[[:space:]]*\.[[:space:]]*)?lints[[:space:]]*\.[[:space:]]*clippy[[:space:]]*[].]|(workspace[[:space:]]*\.[[:space:]]*)?lints[[:space:]]*\.[[:space:]]*clippy[.[:space:]=]|("clippy"|'clippy'|clippy)[.[:space:]=])"#;

/// Ручки роста: пусто — оба числа не выросли или ручка ещё не включена. `doc` — каталог реестра.
pub(super) fn knobs(sides: &Sides, doc: &str, changed: &[String]) -> Result<Vec<String>, String> {
    let registry = format!("{doc}/");
    if !changed.iter().any(|path| {
        Path::new(path).extension().is_some_and(|ext| ext == "rs") && !path.starts_with(&registry)
    }) {
        return Ok(Vec::new());
    }
    let skip = format!(":(exclude){doc}");
    let manifests = ["--", ":(glob)**/Cargo.toml", skip.as_str()];
    if !has_match(sides.dir, sides.parent, ARMED, &manifests)? {
        return Ok(Vec::new());
    }
    let scope = ["--", "*.rs", skip.as_str()];
    let mut out = Vec::new();
    for (name, pattern) in [("lint debt", LABEL), ("root lint attributes", ROOT_ATTR)] {
        let was = count(sides.dir, sides.parent, pattern, &scope)?;
        let now = count(sides.dir, sides.now, pattern, &scope)?;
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
fn count(dir: &Path, tree: &str, pattern: &str, scope: &[&str]) -> Result<usize, String> {
    let out = grep(dir, tree, pattern, scope)?.unwrap_or_default();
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
