//! Адаптер `rustqual-cycles` базы добавочного шага (работа w-gate-cycles): stdout скрипта шага
//! `tools/gate/cycles` и его stderr превращаются в строки базы модулей, вошедших в цикл.
//!
//! Цикл — по рёбрам графа, которые строит rustqual 1.8.3: связи `use crate::<модуль>…` верхнего
//! уровня файла. Связь путём (`crate::x::f()`), `use super::x`, `use` в теле функции или во
//! встроенном `mod {}` ребра не дают, и шаг такой цикл не видит: ограничение
//! `l-cycles-use-edges` (принято).
//!
//! Вывод — по документу на члена рабочего пространства: `{"member": "<имя>", "report": <вывод
//! rustqual --json>}`; документы идут подряд, читает их один разбор, [`json_read::parse_prefix`].
//! В `report` обязан быть `coupling` с массивом `cycles` — массивом циклов, цикл — массив имён
//! модулей. Всё прочее — отказ: ноль документов; документ битый или пустой (пустой вывод
//! rustqual даёт `"report":}`), текст после документов; `member` не строка, `report` не объект;
//! нет `coupling` или `cycles` не той формы (с `--config /dev/null` rustqual не читает
//! `rustqual.toml`; отказ страхует от правки скрипта и от отчёта без анализа связей, например при
//! битом `.rs`: без связей rustqual молчит и даёт «ноль циклов»); множество
//! `member` не равно членам снимка `doc/workspace.tsv` или член повторён. Строка stderr, что
//! после обрезки пробелов начинается с `Warning:`, — тоже отказ ([`super::baseline::refuse_warning`]).
//!
//! Строка базы — на каждый модуль каждого цикла: ключ `<член>::<модуль>`, описание —
//! `cycle of N: a, b, c, and K more` (отсортированный состав цикла, только печать). Повтор ключа
//! свёртывается в первую строку, строки отсортированы по ключу.

use super::baseline::{refuse_warning, Line};
use crate::json_read::{self, Value};
use crate::render::head_and_count;
use crate::workspace;
use std::collections::{BTreeMap, BTreeSet};

/// Имя инструмента в отказах разбора его вывода.
const OUTPUT: &str = "rustqual output";

/// Модулей цикла в описании; остальные — числом.
const MODULES_SHOWN: usize = 3;

/// Строки базы из вывода шага `cycles` (`stdout`), его stderr и имён членов снимка.
pub(super) fn cycles_lines(
    stdout: &str,
    stderr: &str,
    members: &[String],
) -> Result<Vec<Line>, String> {
    refuse_warning(stderr, "rustqual", "cycles")?;
    let documents = documents(stdout)?;
    if documents.is_empty() {
        return Err(format!("{OUTPUT}: no documents"));
    }
    let mut keys = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for document in &documents {
        let member = workspace::required(OUTPUT, document, "member", "string", Value::as_str)?;
        if !seen.insert(member) {
            return Err(format!(
                "{OUTPUT}: member `{member}` appears more than once"
            ));
        }
        for cycle in cycles_of(member, document)? {
            let description = format!(
                "cycle of {}: {}",
                cycle.len(),
                head_and_count(&cycle, MODULES_SHOWN, ", ")
            );
            for module in &cycle {
                keys.entry(format!("{member}::{module}"))
                    .or_insert_with(|| description.clone());
            }
        }
    }
    same_members(&seen, members)?;
    Ok(keys.into_iter().collect())
}

/// Документы вывода подряд; текст между и после них, кроме документов, — отказ.
fn documents(stdout: &str) -> Result<Vec<Value>, String> {
    let (mut rest, mut documents) = (stdout, Vec::new());
    while !rest.trim().is_empty() {
        let (document, after) = json_read::parse_prefix(rest).map_err(|error| {
            format!(
                "{OUTPUT}: document {} is not JSON: {error}",
                documents.len() + 1
            )
        })?;
        documents.push(document);
        rest = after;
    }
    Ok(documents)
}

/// Значение, если оно объект.
fn object(value: &Value) -> Option<&Value> {
    matches!(value, Value::Object(_)).then_some(value)
}

/// Циклы члена: отсортированные составы из `report.coupling.cycles` документа.
fn cycles_of(member: &str, document: &Value) -> Result<Vec<Vec<String>>, String> {
    let tool = format!("{OUTPUT} for {member}");
    let report = workspace::required(&tool, document, "report", "object", object)?;
    let coupling = workspace::required(&tool, report, "coupling", "object", object)?;
    workspace::required(&tool, coupling, "cycles", "array", Value::as_array)?
        .iter()
        .map(|cycle| {
            let mut modules = cycle
                .as_array()
                .and_then(|modules| {
                    modules
                        .iter()
                        .map(|module| module.as_str().map(str::to_owned))
                        .collect::<Option<Vec<String>>>()
                })
                .ok_or_else(|| format!("{tool}: a cycle is not an array of module names"))?;
            modules.sort();
            Ok(modules)
        })
        .collect()
}

/// Множество членов вывода равно членам снимка; отказ называет недостающих и лишних.
fn same_members(seen: &BTreeSet<&str>, members: &[String]) -> Result<(), String> {
    let known: BTreeSet<&str> = members.iter().map(String::as_str).collect();
    let list = |names: Vec<&str>| {
        let names: Vec<String> = names.into_iter().map(str::to_owned).collect();
        head_and_count(&names, 5, ", ")
    };
    let missing: Vec<&str> = known.difference(seen).copied().collect();
    if !missing.is_empty() {
        return Err(format!(
            "{OUTPUT}: no document for the workspace members: {}",
            list(missing)
        ));
    }
    let extra: Vec<&str> = seen.difference(&known).copied().collect();
    if !extra.is_empty() {
        return Err(format!(
            "{OUTPUT}: documents for members outside the workspace snapshot: {}",
            list(extra)
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "baseline_cycles_tests.rs"]
mod tests;
