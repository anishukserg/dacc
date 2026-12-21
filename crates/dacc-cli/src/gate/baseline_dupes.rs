//! Адаптер `cargo-dupes` базы добавочного шага (работа w-gate-dupes): вывод
//! `cargo dupes -p . --format json --min-lines 5` и его stderr превращаются в строки базы
//! подгрупп точных дублей.
//!
//! Вывод — два или три JSON-документа подряд: счётчики (объект с `exact_duplicate_groups`),
//! точные группы и, не всегда, близкие группы (массив; его адаптер не читает). Читает их один
//! разбор, [`json_read::parse_prefix`]. Всё прочее — отказ: меньше двух документов, текст после
//! них, первый не объект со счётчиком, второй не массив, длина второго не равна счётчику.
//! Строка stderr с `Failed to parse` — тоже отказ: непрочитанный файл дал бы «ноль дублей» из
//! слепоты.
//!
//! Точность cargo-dupes структурная (литералы и имена нормируются), а база судит по тексту. Тело
//! члена группы читается из дерева калитки: строки `line_start..=line_end` файла `file`,
//! комментарии сняты `strip_comments`, текст до первой `{` (сигнатура) отброшен, замыкающая `}`
//! члена снята. Длина тела — число непустых строк этого остатка: короче [`MIN_BODY_LINES`] —
//! член в базу не идёт (на границе: 4 непустых строки — не идёт, 5 — идёт). Тело для сравнения —
//! остаток без единого пробельного знака. Подгруппа — члены одного fingerprint с равным телом,
//! не меньше двух; член с иным телом строки не даёт.
//!
//! Строка базы — на каждого члена подгруппы: ключ `<fingerprint>|<файл>|<имя>`, описание —
//! `group of N: файл:строки, …` (только печать). Файл — без `./`; имя замыкания
//! (`closure at …:N`) — `closure`, чтобы номер строки не менял ключ. Повтор ключа свёртывается
//! в первую строку, строки отсортированы по ключу.

use super::baseline::Line;
use crate::json_read::{self, Value};
use crate::record::strip_comments;
use crate::render::head_and_count;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Не короче скольких непустых строк тела член идёт в базу.
const MIN_BODY_LINES: usize = 5;

/// Признак отказа cargo-dupes прочитать файл в stderr.
const FAILED_TO_PARSE: &str = "Failed to parse";

/// Мест в описании подгруппы; остальные — числом.
const PLACES_SHOWN: usize = 4;

/// Место члена группы: файл без `./`, имя для ключа и строки `line_start..=line_end`.
struct Sibling {
    file: String,
    name: String,
    start: usize,
    end: usize,
}

/// Строки базы из вывода шага `cargo dupes` (`stdout`), его stderr и дерева калитки.
pub(super) fn dupes_lines(stdout: &str, stderr: &str, tree: &Path) -> Result<Vec<Line>, String> {
    if let Some(line) = stderr.lines().find(|line| line.contains(FAILED_TO_PARSE)) {
        return Err(format!(
            "cargo dupes did not read a file, its duplicates are unknown: {}",
            line.trim()
        ));
    }
    let mut keys = BTreeMap::new();
    for group in exact_groups(stdout)? {
        let fingerprint = required(&group, "fingerprint", Value::as_str)?;
        let mut by_body: BTreeMap<String, Vec<Sibling>> = BTreeMap::new();
        for member in required(&group, "members", Value::as_array)? {
            let member = member_of(member)?;
            if let Some(body) = body_of(tree, &member)? {
                by_body.entry(body).or_default().push(member);
            }
        }
        for members in by_body.into_values().filter(|members| members.len() > 1) {
            let places: Vec<String> = members
                .iter()
                .map(|m| format!("{}:{}-{}", m.file, m.start, m.end))
                .collect();
            let description = format!(
                "group of {}: {}",
                members.len(),
                head_and_count(&places, PLACES_SHOWN, ", ")
            );
            for member in &members {
                let key = format!("{fingerprint}|{}|{}", member.file, member.name);
                keys.entry(key).or_insert_with(|| description.clone());
            }
        }
    }
    Ok(keys.into_iter().collect())
}

/// Второй документ вывода — точные группы; документы проверены по форме и счётчику.
fn exact_groups(stdout: &str) -> Result<Vec<Value>, String> {
    let refuse = |problem: &str| format!("cargo dupes output: {problem}");
    let (counts, rest) = json_read::parse_prefix(stdout).map_err(|error| refuse(&error))?;
    let announced = required(&counts, "exact_duplicate_groups", Value::as_usize).map_err(|_| {
        refuse("the first document is not an object with a count `exact_duplicate_groups`")
    })?;
    if rest.is_empty() {
        return Err(refuse("fewer than two JSON documents"));
    }
    let (groups, rest) = json_read::parse_prefix(rest).map_err(|error| refuse(&error))?;
    let Value::Array(groups) = groups else {
        return Err(refuse("the second document is not an array of groups"));
    };
    if !rest.is_empty() {
        let near = json_read::parse_prefix(rest).ok();
        if !near.is_some_and(|(near, rest)| near.as_array().is_some() && rest.is_empty()) {
            return Err(refuse("unexpected text after the groups"));
        }
    }
    if groups.len() != announced {
        return Err(refuse(&format!(
            "`exact_duplicate_groups` is {announced}, the second document has {} groups",
            groups.len()
        )));
    }
    Ok(groups)
}

fn member_of(member: &Value) -> Result<Sibling, String> {
    let file = required(member, "file", Value::as_str)?;
    let name = required(member, "name", Value::as_str)?;
    Ok(Sibling {
        file: file.strip_prefix("./").unwrap_or(file).to_owned(),
        name: if name.starts_with("closure at ") {
            "closure".to_owned()
        } else {
            name.to_owned()
        },
        start: required(member, "line_start", Value::as_usize)?,
        end: required(member, "line_end", Value::as_usize)?,
    })
}

/// Тело члена для сравнения; `None` — тело короче порога или `{` в члене нет.
fn body_of(tree: &Path, member: &Sibling) -> Result<Option<String>, String> {
    let Sibling {
        file, start, end, ..
    } = member;
    let text = fs::read_to_string(tree.join(file))
        .map_err(|error| format!("cargo dupes names {file}, which is not read: {error}"))?;
    let lines: Vec<&str> = text
        .lines()
        .skip(start.saturating_sub(1))
        .take((end + 1).saturating_sub(*start))
        .collect();
    if *start == 0 || start > end || lines.len() != end - start + 1 {
        return Err(format!(
            "cargo dupes names lines {start}-{end} outside {file}"
        ));
    }
    let clean = strip_comments(&lines.join("\n"));
    let Some((_, rest)) = clean.split_once('{') else {
        return Ok(None);
    };
    let rest = rest.trim_end();
    let body = rest.strip_suffix('}').unwrap_or(rest);
    let filled = body.lines().filter(|line| !line.trim().is_empty()).count();
    Ok((filled >= MIN_BODY_LINES).then(|| body.split_whitespace().collect()))
}

/// Поле значения, прочитанное `read`; нет или другого вида — отказ с именем поля.
fn required<'a, T>(
    value: &'a Value,
    key: &str,
    read: impl Fn(&'a Value) -> Option<T>,
) -> Result<T, String> {
    value
        .get(key)
        .and_then(read)
        .ok_or_else(|| format!("cargo dupes output: no usable `{key}`"))
}

#[cfg(test)]
#[path = "baseline_dupes_tests.rs"]
mod tests;
