//! Файлы правил качества — защита от ослабления любой правкой (ADR-2026-082 «Первое»,
//! «Четвёртое», ADR-2026-084, работа w-rules-protection). Ужесточение от ослабления текстом не
//! отличить: изменить предел линта вниз или вверх — одна и та же правка. Поэтому любая правка
//! такого файла — ручка, и `Dacc-Loosen` с правом loosen нужен всякому, кто ей пользуется.
//!
//! Что защищено:
//!
//! - файлы умолчания в любом каталоге дерева: `clippy.toml`, `.clippy.toml`, `deny.toml`,
//!   `rustqual.toml`, `dupes.toml`, `.dupes-ignore.toml` (файлы `cargo-dupes`: они снимают его проверку), а также `.cargo/config.toml` и `.cargo/config` (старое имя) — эти два по двум
//!   последним компонентам пути, то есть при любом каталоге над `.cargo`;
//! - файлы ключа `quality_files` в `dacc.toml`, он дополняет умолчание: элемент без `/` — имя файла
//!   в любом каталоге, с `/` внутри — путь от корня репозитория: сам путь и всё под ним, с `/` в конце — каталог от корня
//!   и всё под ним (каталог защищает файлы в нём); в тексте файла судится каждый знак;
//! - таблицы линтов любого `Cargo.toml` — `[lints]`, `[lints.*]`, `[workspace.lints]`,
//!   `[workspace.lints.*]` и точечные ключи `lints.*`, `workspace.lints.*` вне таблиц линтов — по
//!   строкам кода (комментарии, пустые строки и отступы не в счёте); остальное в манифесте, в том числе
//!   `[workspace.dependencies]`, не судится;
//! - файлы баз `quality_baselines`: правка, у которой после неё нет ни одной строки сверх прежних
//!   (мультимножество строк без пустых), — одни удаления и перестановка, свободна; добавленная
//!   строка или лишний повтор — ручка;
//! - файлы баз добавочных шагов `step_<имя>_baseline` по настройке родителя: тот же закон — только
//!   удаления строк;
//! - новый манифест пакета (в родителе файла нет, в коде есть `[package]`) без таблицы линтов — ручка
//!   `lints table missing`: пакет не наследует линты рабочего пространства; виртуальный корень не
//!   пакет, правка существующего манифеста вне таблиц линтов свободна;
//! - сами ключи: убранный элемент списка (сужение) и снятый ключ — ручка, добавление элемента свободно.
//!
//! Защищённость файла считается по настройкам обеих сторон сравнения: правка списка вместе с
//! файлом не выводит файл из-под суда. Тексты ручек названы в `README.md` крейта.

use super::Sides;
use crate::config::Config;
use crate::workspace::{code_part, header};
use std::collections::HashMap;

/// Файлы правил качества, защищённые без настройки.
const DEFAULT_FILES: [&str; 6] = [
    "clippy.toml",
    ".clippy.toml",
    "deny.toml",
    "rustqual.toml",
    "dupes.toml",
    ".dupes-ignore.toml",
];

/// Файлы настройки cargo, защищённые без настройки при любом каталоге над `.cargo`: совпадение по двум
/// последним компонентам пути, новое и старое имя.
const DEFAULT_CARGO: [&str; 2] = [".cargo/config.toml", ".cargo/config"];

/// Имя манифеста: судится его текст линтов, а не весь файл.
const MANIFEST: &str = "Cargo.toml";

/// Путь `path` назван элементом списка: без `/` — имя файла в любом каталоге; с `/` внутри — путь от
/// корня и всё под ним (как `covers` в `review_binding`); с `/` в конце — каталог от корня и всё под
/// ним. Хвостовой `/` разбор ключа сохраняет ровно одним.
fn listed(element: &str, path: &str) -> bool {
    if element.ends_with('/') {
        path.starts_with(element)
    } else if element.contains('/') {
        path == element
            || path
                .strip_prefix(element)
                .is_some_and(|rest| rest.starts_with('/'))
    } else {
        path.rsplit('/').next() == Some(element)
    }
}

fn is_manifest(path: &str) -> bool {
    path.rsplit('/').next() == Some(MANIFEST)
}

fn is_file(path: &str, config: &Config) -> bool {
    DEFAULT_FILES
        .iter()
        .copied()
        .chain(config.quality_files.iter().map(String::as_str))
        .any(|element| listed(element, path))
        || DEFAULT_CARGO.iter().any(|tail| {
            path == *tail
                || path
                    .strip_suffix(tail)
                    .is_some_and(|head| head.ends_with('/'))
        })
}

fn is_baseline(path: &str, config: &Config) -> bool {
    config
        .quality_baselines
        .iter()
        .any(|element| listed(element, path))
}

/// База добавочного шага `step_<имя>_baseline` в настройке `config`: тот же путь от корня.
fn is_step_baseline(path: &str, config: &Config) -> bool {
    config
        .extra_steps
        .iter()
        .any(|step| step.baseline.as_deref() == Some(path))
}

/// Путь, правка которого может быть ручкой этого модуля: слияние, которое его трогает, судится против
/// опорного дерева (`reference::Scope::All`).
pub(super) fn protects(path: &str, config: &Config) -> bool {
    is_manifest(path)
        || is_file(path, config)
        || is_baseline(path, config)
        || is_step_baseline(path, config)
}

/// Ручки правок защищённых файлов в `changed` и сужения ключей между `old` и `new`.
pub(super) fn knobs(sides: &Sides, old: &Config, new: &Config, changed: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for (key, was, now) in [
        ("quality_files", &old.quality_files, &new.quality_files),
        (
            "quality_baselines",
            &old.quality_baselines,
            &new.quality_baselines,
        ),
    ] {
        for element in was.iter().filter(|element| !now.contains(element)) {
            out.push(format!("{key} narrowed: {element}"));
        }
    }
    for path in changed {
        let (before, after) = (sides.before(path), sides.after(path));
        // Базу шага судит настройка родителя: база, введённая вместе с ключом, — ужесточение (адаптер,
        // что читает код шага как отчёт, вводится ручкой в `extra_steps`).
        if is_baseline(path, old) || is_baseline(path, new) || is_step_baseline(path, old) {
            if !only_deletions(
                before.as_deref().unwrap_or_default(),
                after.as_deref().unwrap_or_default(),
            ) {
                out.push(format!("quality baseline grew: {path}"));
            }
        } else if is_manifest(path) {
            let (was, now) = (
                protected_text(path, before.as_deref()),
                protected_text(path, after.as_deref()),
            );
            // Новый пакет без таблицы линтов не наследует линты рабочего пространства: изменения
            // таблицы нет, но дыра есть. Виртуальный корень (без `[package]`) не пакет.
            let new_package = before.is_none()
                && after.as_deref().is_some_and(has_package)
                && now.as_deref().is_none_or(str::is_empty);
            if new_package {
                out.push(format!("lints table missing: {path}"));
            } else if was != now {
                out.push(format!("lints table changed: {path}"));
            }
        } else if (is_file(path, old) || is_file(path, new)) && before != after {
            out.push(format!("quality file changed: {path}"));
        }
    }
    out
}

/// В коде манифеста (не в комментариях) есть таблица `[package]`: заголовок `package` или `package.*`,
/// либо точечный ключ `package.*` или встроенная таблица `package = { … }` в корне.
fn has_package(manifest: &str) -> bool {
    let mut in_table = false;
    manifest.lines().any(|raw| {
        let line = code_part(raw).trim();
        if let Some(name) = header(line) {
            in_table = true;
            name == "package" || name.starts_with("package.")
        } else {
            let key = line.replace(' ', "");
            !in_table && (key.starts_with("package.") || key.starts_with("package="))
        }
    })
}

/// Судимый текст файла: у манифеста — строки кода таблиц линтов, у остальных — весь текст; `None` —
/// файла нет (манифест без линтов и отсутствующий манифест равны).
fn protected_text(path: &str, text: Option<&str>) -> Option<String> {
    if is_manifest(path) {
        Some(lints_text(text.unwrap_or_default()))
    } else {
        text.map(str::to_owned)
    }
}

/// Строки кода таблиц линтов манифеста, обрезанные и склеенные `\n`. Таблица линтов — любой путь
/// `lints`, `lints.*`, `workspace.lints`, `workspace.lints.*`: заголовком, ключом с точками в
/// корне или в `[workspace]`. Значение на нескольких строках входит целиком.
fn lints_text(manifest: &str) -> String {
    let mut section = String::new();
    let (mut depth, mut keep) = (0_i32, false);
    let mut out: Vec<&str> = Vec::new();
    for raw in manifest.lines() {
        let line = code_part(raw).trim();
        if line.is_empty() {
            continue;
        }
        if depth > 0 {
            // Продолжение значения: не заголовок и не ключ, даже если похоже.
            if keep {
                out.push(line);
            }
            depth += brackets(line);
            continue;
        }
        if let Some(name) = header(line) {
            keep = is_lints(&name);
            section = name;
        } else if let Some((key, value)) = line.split_once('=') {
            let key: String = key.chars().filter(|c| !c.is_whitespace()).collect();
            let full = if section.is_empty() {
                key
            } else {
                format!("{section}.{key}")
            };
            keep = is_lints(&full);
            depth = brackets(value).max(0);
        } else {
            keep = is_lints(&section);
        }
        if keep {
            out.push(line);
        }
    }
    out.join("\n")
}

/// Путь ключа или таблицы — линты пакета или рабочего пространства.
fn is_lints(path: &str) -> bool {
    ["lints", "workspace.lints"].iter().any(|root| {
        path == *root
            || path
                .strip_prefix(root)
                .is_some_and(|rest| rest.starts_with('.'))
    })
}

/// Баланс открытых и закрытых скобок `[` и `{` в значении вне кавычек.
fn brackets(text: &str) -> i32 {
    let mut quote = None;
    let mut balance = 0;
    for symbol in text.chars() {
        match (quote, symbol) {
            (None, '"' | '\'') => quote = Some(symbol),
            (Some(open), _) if open == symbol => quote = None,
            (None, '[' | '{') => balance += 1,
            (None, ']' | '}') => balance -= 1,
            _ => {}
        }
    }
    balance
}

/// После правки нет ни одной строки сверх прежних: одни удаления или перестановка. Пустые строки не в
/// счёте; повтор строки сверх прежнего числа — добавление.
fn only_deletions(before: &str, after: &str) -> bool {
    let mut left: HashMap<&str, usize> = HashMap::new();
    for line in before.lines().map(str::trim_end).filter(|l| !l.is_empty()) {
        *left.entry(line).or_default() += 1;
    }
    after
        .lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .all(|line| match left.get_mut(line) {
            Some(count) if *count > 0 => {
                *count -= 1;
                true
            }
            _ => false,
        })
}

#[cfg(test)]
#[path = "quality_tests.rs"]
mod tests;
