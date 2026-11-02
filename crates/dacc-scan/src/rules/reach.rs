//! Поля `members`, `scope` и `tests` записи `rule!`: охват правила (работа w-rule-scope) и его
//! тестовые пути (работа w-rule-test-paths), ADR-2026-068.
//!
//! Охват и тестовые пути — не параметры меры, а необязательные поля правила (`dacc_rules::reach`):
//! запись без них собирается как прежде. Поля пишутся после `known` и `inventory` в фиксированном порядке, скан
//! отказывает при другом раньше компилятора. Скан читает только литералы, а годность охвата мере
//! судит тот же `dacc_rules::Rule::validate`, что разбирает проекцию. Элементы `members` — шаблоны
//! имён (работа w-members-glob, ADR-2026-070), и против снимка рабочего пространства их судит
//! `dacc_rules::members_fault`: элемент, который не выбирает (включающий) или не убирает
//! (исключение) ни одного члена, и правило, у которого после исключений не осталось ни одного
//! члена, — отказ с именем правила и элемента: правило, что нигде не действует, не рождается.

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

/// Члены, названные правилами, судятся против снимка рабочего пространства реестра (работа
/// w-members-glob): каждый включающий элемент выбирает члена снимка, каждое исключение убирает
/// члена, которого выбрали включающие, и после исключений остаётся хотя бы один член. Снимок читают
/// только когда члены названы: реестр без них от снимка не зависит. Нет снимка — члены неизвестны:
/// отказ, а не молчаливое «любой». Отказ называет файл записи, правило и элемент.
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
    for rule in rules.iter().filter(|rule| !rule.members.is_empty()) {
        if let Err(fault) = dacc_rules::members_fault(&rule.members, &names) {
            let snapshot = format!("{shown} (members: {})", names.join(", "));
            return Err(ScanError::parse(
                &rule.file,
                fault_message(&rule.id, &rule.members, &fault, &snapshot),
            ));
        }
    }
    Ok(())
}

/// Текст отказа: правило, элемент и что с ним делать. Имя без знаков отказывает прежним текстом.
fn fault_message(
    id: &str,
    members: &[String],
    fault: &dacc_rules::MembersFault,
    snapshot: &str,
) -> String {
    use dacc_rules::MembersFault::{DeadExclusion, DeadInclude, NoMember, Syntax};
    match fault {
        Syntax(reason) => format!("rule `{id}`: parameter `members`: {reason}"),
        DeadInclude(text) if !text.contains(['*', '?']) => format!(
            "rule `{id}`: the member `{text}` is not in the workspace snapshot {snapshot} — fix the name or run cargo dacc emit workspace"
        ),
        DeadInclude(text) => format!(
            "rule `{id}`: the member pattern `{text}` selects no member of the workspace snapshot {snapshot} — fix the pattern or run cargo dacc emit workspace"
        ),
        DeadExclusion(text) => format!(
            "rule `{id}`: the exclusion `{text}` removes no member that the other member patterns select in the workspace snapshot {snapshot} — remove it or fix the pattern"
        ),
        NoMember => {
            let listed: Vec<String> = members.iter().map(|item| format!("`{item}`")).collect();
            format!(
                "rule `{id}`: the members {} leave no member of the workspace snapshot {snapshot}, so the rule would judge nothing — fix the patterns",
                listed.join(", ")
            )
        }
    }
}
