//! Адаптер `find-dup-defs` базы добавочного шага (работа w-gate-dup-defs): вывод
//! `find-dup-defs --only rs --json …`, его stderr и дерево калитки превращаются в строки базы
//! близких копий.
//!
//! Порог (`--error-thickness`) и каталоги задаёт команда шага в `dacc.toml` проекта: адаптер их не
//! знает и не читает, поэтому правка команды — ручка ослабления (`loosening::extra_steps`).
//! Код выхода 1 инструмента (есть ERROR) — отчёт, его судит адаптер (`Adapter::reports_code`).
//!
//! Вывод — один документ JSON `{"groups": […], "summary": {…}}`. Всё прочее — отказ: не JSON, нет
//! `groups` или `summary.total`, `summary.total` не равен числу групп, `total` равен нулю (дерево с
//! кодом всегда даёт группы, а несуществующий каталог инструмент молча считает пустым), неизвестный
//! `severity`, член без `file` или `line`, любая строка в stderr, строка определения члена, из
//! которой не читается имя.
//!
//! Находка — член кластера уровня ERROR (WARNING и INFO в базу не идут). Строка базы — на члена:
//! ключ `<вид>|<имя члена>|<файл>`, описание — `<имя кластера>: also in <прочие файлы>`. Имя члена
//! инструмент в JSON не даёт (у кластеров cross-name и type-3 имя кластера склеено из имён членов
//! и зависит от состава), поэтому оно читается из дерева: строка `file:line` — строка определения
//! (`fn`, `const`, `static`, `struct`, `enum`, `type`, `trait`, `union`, `mod` с модификаторами).
//! Если в файле несколько членов одного вида и имени (в одном или в разных кластерах), второй по
//! порядку строк получает ключ с `|#2`, третий — с `|#3`. Ключ не зависит от номеров строк, от
//! состава кластера и от числа участников: состав меняется — ключи прочих членов прежние; член
//! переименован — новая строка только его файла. Ключ — голое имя, без пути `impl` или модуля:
//! обмен копий между двумя `impl` одного файла с тем же видом и именем в одном коммите не виден.
//! Строки идут по виду, имени и файлу (порядок кортежа, не порядок строки ключа); база сверяется
//! множествами ключей (`gate::baseline`), порядок в ней не судится. Сигнала «файл не
//! разобран» у инструмента нет: такой файл, каталог, которого нет среди других каталогов команды,
//! и каталоги `build`, `dist`, `target`, `node_modules`, что инструмент пропускает сам, не
//! судятся — граница, названная в ограничении.

use super::baseline::{refuse_stderr, Line};
use crate::json_read::{self, Value};
use crate::render::head_and_count;
use crate::workspace;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// Имя инструмента в отказах разбора его вывода.
const REPORT: &str = "find-dup-defs output";

/// Уровни кластера, которые знает адаптер; ERROR — находка.
const SEVERITIES: [&str; 3] = ["ERROR", "WARNING", "INFO"];

/// Файлов в описании члена; остальные — числом.
const FILES_SHOWN: usize = 4;

/// Члены одного вида, имени и файла: строка в файле и описание.
type Siblings = BTreeMap<usize, String>;

/// Слова перед именем определения, которые идут дальше (`pub`, `const fn`, `unsafe`, …).
const MODIFIERS: [&str; 3] = ["async", "unsafe", "default"];

/// Слова определения: за ними идёт имя.
const DEFINERS: [&str; 9] = [
    "fn", "const", "static", "struct", "enum", "type", "trait", "union", "mod",
];

/// Строки базы из вывода шага `find-dup-defs` (`stdout`), его stderr и дерева калитки (`tree`).
pub(super) fn dup_defs_lines(stdout: &str, stderr: &str, tree: &Path) -> Result<Vec<Line>, String> {
    refuse_stderr(stderr, "find-dup-defs", "duplicates")?;
    let mut places: BTreeMap<(String, String, String), Siblings> = BTreeMap::new();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for group in groups(stdout)? {
        let severity = workspace::required(REPORT, &group, "severity", "string", Value::as_str)?;
        if !SEVERITIES.contains(&severity) {
            return Err(format!("{REPORT}: unknown severity `{severity}`"));
        }
        let kind = workspace::required(REPORT, &group, "kind", "string", Value::as_str)?;
        let cluster = workspace::required(REPORT, &group, "name", "string", Value::as_str)?;
        let mut members = Vec::new();
        for member in workspace::required(REPORT, &group, "members", "array", Value::as_array)? {
            let file = workspace::required(REPORT, member, "file", "string", Value::as_str)?;
            let line = workspace::required(REPORT, member, "line", "count", Value::as_usize)?;
            members.push((file.strip_prefix("./").unwrap_or(file), line));
        }
        if severity != "ERROR" {
            continue;
        }
        let files: BTreeSet<&str> = members.iter().map(|(file, _)| *file).collect();
        for (file, line) in members {
            let others: Vec<String> = files
                .iter()
                .filter(|other| **other != file)
                .map(|other| (*other).to_owned())
                .collect();
            let description = if others.is_empty() {
                format!("{cluster}: same file only")
            } else {
                let more = head_and_count(&others, FILES_SHOWN, ", ");
                format!("{cluster}: also in {more}")
            };
            if !texts.contains_key(file) {
                let text = fs::read_to_string(tree.join(file))
                    .map_err(|error| format!("{REPORT}: {file}:{line} is not read: {error}"))?;
                texts.insert(file.to_owned(), text);
            }
            let name = texts
                .get(file)
                .and_then(|text| member_name(text, line))
                .ok_or_else(|| format!("{REPORT}: no definition name at {file}:{line}"))?;
            places
                .entry((kind.to_owned(), name.to_owned(), file.to_owned()))
                .or_default()
                .entry(line)
                .or_insert(description);
        }
    }
    Ok(places
        .into_iter()
        .flat_map(|((kind, name, file), siblings)| {
            siblings
                .into_values()
                .enumerate()
                .map(move |(index, description)| {
                    let number = if index == 0 {
                        String::new()
                    } else {
                        format!("|#{}", index + 1)
                    };
                    (format!("{kind}|{name}|{file}{number}"), description)
                })
        })
        .collect())
}

/// Имя определения на строке `line` (с 1) текста: после видимости и модификаторов слово определения
/// и за ним имя. `None` — строки нет или в ней нет определения.
fn member_name(text: &str, line: usize) -> Option<&str> {
    let mut rest = text.lines().nth(line.checked_sub(1)?)?.trim_start();
    loop {
        let (word, after) = rest.split_at(word_len(rest));
        let after = after.trim_start();
        rest = match word {
            "pub" => after
                .strip_prefix('(')
                .and_then(|group| group.split_once(')'))
                .map_or(after, |(_, tail)| tail.trim_start()),
            "extern" => after
                .strip_prefix('"')
                .and_then(|abi| abi.split_once('"'))
                .map_or(after, |(_, tail)| tail.trim_start()),
            "const" if starts_with_word(after, &["fn", "async", "unsafe", "extern"]) => after,
            word if MODIFIERS.contains(&word) => after,
            word if DEFINERS.contains(&word) => {
                let name = after.strip_prefix("mut ").unwrap_or(after).trim_start();
                // `r#type`: имя целиком, с приставкой сырого идентификатора.
                let raw = if name.starts_with("r#") { 2 } else { 0 };
                let end = raw + word_len(&name[raw..]);
                return name.get(..end).filter(|_| end > raw);
            }
            _ => return None,
        };
    }
}

/// Длина слова (буквы, цифры, `_`) в начале текста.
fn word_len(text: &str) -> usize {
    text.find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(text.len())
}

/// Текст начинается с одного из слов целиком.
fn starts_with_word(text: &str, words: &[&str]) -> bool {
    words.iter().any(|word| {
        text.strip_prefix(word)
            .is_some_and(|tail| word_len(tail) == 0)
    })
}

/// Группы отчёта; документ проверен по форме и счётчику `summary.total`.
fn groups(stdout: &str) -> Result<Vec<Value>, String> {
    let report = json_read::parse(stdout).map_err(|error| format!("{REPORT}: {error}"))?;
    let groups = workspace::required(REPORT, &report, "groups", "array", Value::as_array)?;
    let summary = workspace::required(REPORT, &report, "summary", "object", |value| {
        value.get("total").map(|_| value)
    })?;
    let total = workspace::required(REPORT, summary, "total", "count", Value::as_usize)?;
    if total != groups.len() {
        return Err(format!(
            "{REPORT}: `summary.total` is {total}, the report has {} groups",
            groups.len()
        ));
    }
    if total == 0 {
        return Err(format!(
            "{REPORT}: `summary.total` is 0: no duplicates in a tree with code means no directory was read"
        ));
    }
    Ok(groups.to_vec())
}

#[cfg(test)]
#[path = "baseline_dup_defs_tests.rs"]
mod tests;
