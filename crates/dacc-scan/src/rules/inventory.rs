//! Поле `inventory` записи `rule!`: закрепления правила `PatternInventory` (работа
//! w-rule-pattern-inventory).
//!
//! Закрепление — не долг: у него нет исполнителя, и `debt_capacity` его не считает, поэтому оно
//! лежит не в `known`, а в своём поле: список `&[("путь", число), …]` — путь файла от корня
//! рабочего пространства и допустимое число вхождений. Скан читает только литералы; число
//! положительное (ноль закреплением не бывает: файл без закрепления и есть «ноль»), путь не
//! повторяется. Поле необязательно и пишется последним, после `known`: макрос `rule!` читает
//! ровно такой порядок, а скан отказывает при другом раньше компилятора. Закрепления бывают
//! только у `PatternInventory`, а известный долг у него не бывает.

use syn::{Expr, Ident};

use super::{number, path_literal, tokens, ScannedPin};
use crate::ScanError;

/// Поля записи с закреплениями идут в порядке макроса.
const ORDER: [&str; 4] = ["origin", "measure", "known", "inventory"];

/// Имя меры в проекции, которой принадлежат закрепления.
const KIND: &str = "pattern-inventory";

/// Порядок полей записи с `inventory`: `origin`, `measure`, `known`, `inventory`.
pub(super) fn check_order(
    fields: &[(Ident, Expr)],
    fail: &dyn Fn(String) -> ScanError,
) -> Result<(), ScanError> {
    let written: Vec<String> = fields.iter().map(|(name, _)| name.to_string()).collect();
    if written.iter().map(String::as_str).eq(ORDER) {
        return Ok(());
    }
    Err(fail(format!(
        "a rule! record with `inventory` writes its fields in the order {}, found {}",
        ORDER.join(", "),
        written.join(", ")
    )))
}

/// Закрепления из выражения `&[("путь", число), …]`.
pub(super) fn pins_of(
    expr: &Expr,
    fail: &dyn Fn(String) -> ScanError,
) -> Result<Vec<ScannedPin>, ScanError> {
    let list = match expr {
        Expr::Reference(r) => &*r.expr,
        other => other,
    };
    let Expr::Array(array) = list else {
        return Err(fail(format!(
            "inventory must be a literal list `&[(path, count), …]`, found `{}`",
            tokens(expr)
        )));
    };
    let mut found: Vec<ScannedPin> = Vec::new();
    for element in &array.elems {
        let pin = pin_of(element, fail)?;
        if found.iter().any(|other| other.path == pin.path) {
            return Err(fail(format!("duplicate inventory path `{}`", pin.path)));
        }
        found.push(pin);
    }
    Ok(found)
}

fn pin_of(expr: &Expr, fail: &dyn Fn(String) -> ScanError) -> Result<ScannedPin, ScanError> {
    let pair = match expr {
        Expr::Tuple(tuple) if tuple.elems.len() == 2 => (&tuple.elems[0], &tuple.elems[1]),
        other => {
            return Err(fail(format!(
                "an inventory entry must be a `(path, count)` pair, found `{}`",
                tokens(other)
            )))
        }
    };
    let path = path_literal("an inventory entry", pair.0, fail)?;
    let count = number(&format!("the count of `{path}`"), pair.1, fail)?;
    Ok(ScannedPin { path, count })
}

/// Закрепления бывают только у `PatternInventory`, а известный долг у него не бывает: два списка
/// в одном `dacc.allow` по одной паре «правило — путь» нельзя прочитать однозначно, а закреплённое
/// не должно считаться долгом.
pub(super) fn check_belonging(
    kind: &str,
    known: usize,
    pins: usize,
    fail: &dyn Fn(String) -> ScanError,
) -> Result<(), ScanError> {
    if kind == KIND && known > 0 {
        return Err(fail(
            "known debt does not apply to a PatternInventory rule — record the accepted sites in `inventory`, which is not debt and not counted in debt_capacity"
                .to_owned(),
        ));
    }
    if kind != KIND && pins > 0 {
        return Err(fail(format!(
            "inventory belongs to a PatternInventory rule, and this rule's measure is `{kind}` — remove the field or change the measure"
        )));
    }
    Ok(())
}
