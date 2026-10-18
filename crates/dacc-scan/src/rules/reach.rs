//! Поля `members`, `scope` и `tests` записи `rule!`: охват правила (работа w-rule-scope) и его
//! тестовые пути (работа w-rule-test-paths), ADR-2026-068.
//!
//! Охват и тестовые пути — не параметры меры, а необязательные поля правила (`dacc_rules::reach`):
//! запись без них собирается как прежде. Поля пишутся после `known` и `inventory` в фиксированном порядке, скан
//! отказывает при другом раньше компилятора. Скан читает только литералы, а годность охвата мере
//! судит тот же `dacc_rules::Rule::validate`, что разбирает проекцию. Член, которого нет в
//! снимке рабочего пространства, — отказ с именем члена: правило, что нигде не действует, не
//! рождается.

use std::path::Path;

use syn::{Expr, Ident};

use super::measure::list_literal;
use super::ScannedRule;
use crate::{workspace, ScanError};

/// Поля записи в порядке макроса; необязательные можно опустить.
const ORDER: [&str; 7] = [
    "origin",
    "measure",
    "known",
    "inventory",
    "members",
    "scope",
    "tests",
];

/// Порядок полей записи с необязательным полем: поля, что есть, идут в порядке `ORDER`.
pub(super) fn check_order(
    fields: &[(Ident, Expr)],
    fail: &dyn Fn(String) -> ScanError,
) -> Result<(), ScanError> {
    let written: Vec<String> = fields.iter().map(|(name, _)| name.to_string()).collect();
    let expected = ORDER
        .iter()
        .copied()
        .filter(|name| written.iter().any(|w| w == name));
    if written.iter().map(String::as_str).eq(expected) {
        return Ok(());
    }
    Err(fail(format!(
        "a rule! record with `inventory`, `members`, `scope` or `tests` writes its fields in the order {} (leave out the optional ones it does not use), found {}",
        ORDER.join(", "),
        written.join(", ")
    )))
}

/// Список из поля `members`, `scope` или `tests`: непустой литерал `&[…]`. Пустой список не
/// пишется: пустое поле — отсутствие поля, и у него одна запись.
pub(super) fn reach_list(
    name: &str,
    expr: &Expr,
    fail: &dyn Fn(String) -> ScanError,
) -> Result<Vec<String>, ScanError> {
    let items = list_literal(name, expr, fail)?;
    if items.is_empty() {
        return Err(fail(format!(
            "{name} is empty — leave the field out {}",
            match name {
                "members" => "to mean all members",
                "scope" => "to mean all files",
                _ => "to add no test paths",
            }
        )));
    }
    Ok(items)
}

/// Охват и тестовые пути (`(члены, область, тесты)`) годятся мере правила: тот же отказ, что у
/// разбора проекции.
pub(super) fn check_belonging(
    measure: &dacc_rules::MeasureBuf,
    (members, scope, tests): (&[String], &[String], &[String]),
    fail: &dyn Fn(String) -> ScanError,
) -> Result<(), ScanError> {
    let mut rule = dacc_rules::Rule::new("r-checked", measure.clone());
    rule.members = members.to_vec();
    rule.scope = scope.to_vec();
    rule.tests = tests.to_vec();
    rule.validate().map_err(fail)
}

/// Каждый член, названный правилами, входит в снимок рабочего пространства реестра. Снимок читают
/// только когда члены названы: реестр без них от снимка не зависит. Нет снимка — члены неизвестны:
/// отказ, а не молчаливое «любой».
pub(super) fn check_members(registry_dir: &Path, rules: &[ScannedRule]) -> Result<(), ScanError> {
    if rules.iter().all(|rule| rule.members.is_empty()) {
        return Ok(());
    }
    let Some((shown, members)) = workspace::read(registry_dir)? else {
        let shown = registry_dir.join(workspace::FILE).display().to_string();
        let rule = rules.iter().find(|rule| !rule.members.is_empty());
        let file = rule.map_or(shown.as_str(), |rule| rule.file.as_str());
        return Err(ScanError::parse(
            file,
            format!(
                "the rule names members, but there is no workspace snapshot at {shown} — run cargo dacc emit workspace"
            ),
        ));
    };
    let names: Vec<String> = members.into_iter().map(|member| member.name).collect();
    for rule in rules {
        for member in &rule.members {
            if !names.contains(member) {
                return Err(ScanError::parse(
                    &rule.file,
                    format!(
                        "the member `{member}` is not in the workspace snapshot {shown} (members: {}) — fix the name or run cargo dacc emit workspace",
                        names.join(", ")
                    ),
                ));
            }
        }
    }
    Ok(())
}
