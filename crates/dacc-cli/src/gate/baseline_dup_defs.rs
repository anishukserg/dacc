//! Адаптер `find-dup-defs` базы добавочного шага (работа w-gate-dup-defs): вывод
//! `find-dup-defs --only rs --json …` и его stderr превращаются в строки базы близких копий.
//!
//! Порог (`--error-thickness`) и каталоги задаёт команда шага в `dacc.toml` проекта: адаптер их не
//! знает и не читает, поэтому правка команды — ручка ослабления (`loosening::extra_steps`).
//! Код выхода 1 инструмента (есть ERROR) — отчёт, его судит адаптер (`Adapter::reports_code`).
//!
//! Вывод — один документ JSON `{"groups": […], "summary": {…}}`. Всё прочее — отказ: не JSON, нет
//! `groups` или `summary.total`, `summary.total` не равен числу групп, `total` равен нулю (дерево с
//! кодом всегда даёт группы, а несуществующий каталог инструмент молча считает пустым), неизвестный
//! `severity`, член без `file` или `line`, любая строка в stderr.
//!
//! Находка — член кластера уровня ERROR (WARNING и INFO в базу не идут). Строка базы — на члена:
//! ключ `<вид>|<имя>|<файл>`, описание — прочие файлы кластера. Если в файле несколько членов
//! одного вида и имени (в одном или в разных кластерах), второй по порядку строк получает ключ с
//! `|#2`, третий — с `|#3`. Ключ не зависит от номеров строк и от числа участников кластера, и
//! строки отсортированы по ключу. Сигнала «файл не разобран» у инструмента нет: такой файл и каталог,
//! которого нет среди других каталогов команды, не судятся — граница, названная в ограничении.

use super::baseline::{refuse_stderr, Line};
use crate::json_read::{self, Value};
use crate::render::head_and_count;
use crate::workspace;
use std::collections::{BTreeMap, BTreeSet};

/// Имя инструмента в отказах разбора его вывода.
const REPORT: &str = "find-dup-defs output";

/// Уровни кластера, которые знает адаптер; ERROR — находка.
const SEVERITIES: [&str; 3] = ["ERROR", "WARNING", "INFO"];

/// Файлов в описании члена; остальные — числом.
const FILES_SHOWN: usize = 4;

/// Члены одного вида, имени и файла: строка в файле и описание.
type Siblings = BTreeMap<usize, String>;

/// Строки базы из вывода шага `find-dup-defs` (`stdout`) и его stderr.
pub(super) fn dup_defs_lines(stdout: &str, stderr: &str) -> Result<Vec<Line>, String> {
    refuse_stderr(stderr, "find-dup-defs", "duplicates")?;
    let mut places: BTreeMap<(String, String, String), Siblings> = BTreeMap::new();
    for group in groups(stdout)? {
        let severity = workspace::required(REPORT, &group, "severity", "string", Value::as_str)?;
        if !SEVERITIES.contains(&severity) {
            return Err(format!("{REPORT}: unknown severity `{severity}`"));
        }
        let kind = workspace::required(REPORT, &group, "kind", "string", Value::as_str)?;
        let name = workspace::required(REPORT, &group, "name", "string", Value::as_str)?;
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
                "same file only".to_owned()
            } else {
                format!("also in {}", head_and_count(&others, FILES_SHOWN, ", "))
            };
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
