//! Граф рабочего пространства в сборке реестра (решение 68, срез s-workspace-graph): записи
//! `rule!` с мерами графа судятся по снимку `workspace.tsv`, а не крейтом — крейт видит только
//! себя. Скан читает снимок и порождает утверждения `const _: () = assert!(…)`: на каждого члена
//! (`LintsInherited`, `BuildScripts` — `graph/scripts.rs`), на каждое ребро между двумя членами
//! (`BannedEdges`, `graph/edges.rs`) или одно на весь граф (`Acyclic`, `graph/cycles.rs`); вычисляет их
//! компилятор над записью правила
//! (`<ident>::RULE`), поэтому нарушение — ошибка E0080 сборки реестра, а не находка отдельной
//! программы.
//!
//! Утверждение несёт сообщение, собранное сканом: форматированная паника в `const` недоступна,
//! а сообщение обязано называть член, ребро или цикл и правило. Факты о снимке (откуда линты, какие
//! рёбра) — аргументы утверждения, судит правило: записанный долг, пара, виды и вид меры читаются
//! из записи.
//!
//! Правило графа без снимка, со снимком без членов и с записью долга, что не называет манифест
//! члена, — отказ скана: проверять нечем, а пустая проверка не бывает зелёной. Мера графа, у
//! которой в скане нет судьи, тоже отказ: молчаливый проход был бы обходом.

mod cycles;
mod edges;
mod scripts;

use std::fmt::Write as _;
use std::path::Path;

use dacc_core::anchor_rules::slug_ident;
use dacc_rules::{MeasureBuf, MeasureOf};

use crate::rules::{ScannedKnown, ScannedRule};
use crate::workspace::{self, Member};
use crate::ScanError;

/// Известный долг правила графа, который не зависит от снимка. `LintsInherited`: единица на
/// манифест члена (долг члена — 0 или 1). `BannedEdges`: долга нет — ребро убирают, а правило
/// ослабляют ручкой. Другая запись — отказ при чтении записи правила, до снимка и до порождения
/// проекций.
pub(crate) fn check_known(
    kind: &str,
    params: &str,
    known: &[ScannedKnown],
    fail: &dyn Fn(String) -> ScanError,
) -> Result<(), ScanError> {
    let Ok(measure) = MeasureBuf::parse(kind, params) else {
        return Ok(());
    };
    match measure {
        MeasureOf::LintsInherited => match known.iter().find(|entry| entry.measure != 1) {
            Some(entry) => Err(fail(format!(
                "the known measure of `{}` is {}, but a graph rule records one debt per member manifest: write 1",
                entry.path, entry.measure
            ))),
            None => Ok(()),
        },
        MeasureOf::BannedEdges { .. } => match known.first() {
            Some(entry) => Err(fail(format!(
                "a banned-edges rule has no known debt, found `{}`: remove the dependency, or narrow or remove the rule",
                entry.path
            ))),
            None => Ok(()),
        },
        MeasureOf::BuildScripts { .. } => match known.first() {
            Some(entry) => Err(fail(format!(
                "a build-scripts rule has no known debt, found `{}`: the allowed list is the list of permissions, add the member to it or remove its build script",
                entry.path
            ))),
            None => Ok(()),
        },
        MeasureOf::Acyclic { .. } => match known.first() {
            Some(entry) => Err(fail(format!(
                "an acyclic rule has no known debt, found `{}`: remove one of the dependencies of the cycle, or narrow the kinds of the rule",
                entry.path
            ))),
            None => Ok(()),
        },
        _ => Ok(()),
    }
}

/// Утверждения правил графа реестра. Нет таких правил — пусто, и снимок не нужен.
pub(crate) fn emit_checks(registry_dir: &Path, rules: &[ScannedRule]) -> Result<String, ScanError> {
    let mut graph: Vec<(&ScannedRule, MeasureBuf)> = Vec::new();
    for rule in rules {
        let measure = MeasureBuf::parse(&rule.measure_kind, &rule.measure_params)
            .map_err(|detail| ScanError::parse(&rule.file, detail))?;
        if measure.is_graph() {
            graph.push((rule, measure));
        }
    }
    let Some((first, _)) = graph.first() else {
        return Ok(String::new());
    };
    let Some((snapshot, members)) = workspace::read(registry_dir)? else {
        return Err(ScanError::parse(
            &first.file,
            format!(
                "the rule judges the workspace graph, but the registry has no {}: run cargo dacc emit workspace",
                workspace::FILE
            ),
        ));
    };
    if members.is_empty() {
        return Err(ScanError::parse(
            &first.file,
            format!(
                "the rule judges the workspace graph, but {snapshot} has no members: run cargo dacc emit workspace"
            ),
        ));
    }
    let mut out = String::new();
    for (rule, measure) in graph {
        match measure {
            MeasureOf::LintsInherited => lints_checks(rule, &members, &snapshot, &mut out)?,
            MeasureOf::BannedEdges {
                from, to, reason, ..
            } => edges::checks(rule, (&from, &to, &reason), &members, &snapshot, &mut out)?,
            MeasureOf::BuildScripts { allowed } => {
                scripts::checks(rule, &allowed, &members, &snapshot, &mut out)?
            }
            MeasureOf::Acyclic { kinds } => {
                cycles::checks(rule, &kinds, &members, &snapshot, &mut out)?
            }
            other => {
                return Err(ScanError::parse(
                    &rule.file,
                    format!(
                        "the graph measure `{}` has no judge in the scan",
                        other.kind()
                    ),
                ))
            }
        }
    }
    Ok(out)
}

/// `LintsInherited`: на каждого члена утверждение «линты наследуются или манифест записан», а на
/// каждого члена с записью — «запись ещё нужна». Запись долга называет манифест члена; чужой
/// путь — отказ с путём.
fn lints_checks(
    rule: &ScannedRule,
    members: &[Member],
    snapshot: &str,
    out: &mut String,
) -> Result<(), ScanError> {
    for entry in &rule.known {
        if !members.iter().any(|member| member.manifest() == entry.path) {
            return Err(ScanError::parse(
                &rule.file,
                format!(
                    "the known path `{}` is not the manifest of a member of {snapshot}: a debt of a graph rule names <member dir>/Cargo.toml",
                    entry.path
                ),
            ));
        }
    }
    let ident = slug_ident(&rule.id);
    let id = &rule.id;
    let _ = writeln!(
        out,
        "// Every member of the workspace snapshot inherits the workspace lints or has its manifest recorded as known debt of {id} — the compiler evaluates it."
    );
    for member in members {
        let (manifest, name) = (member.manifest(), &member.name);
        let (variant, shown) = (member.lints.variant(), member.lints.shown());
        let message = format!(
            "dacc: the rule {id}: the member {name} has lints={shown}, not lints=workspace — add `[lints] workspace = true` to {manifest} or record the manifest as known debt of the rule"
        );
        let _ = writeln!(
            out,
            "const _: () = assert!(dacc_work::lints_inherited_or_known(&{ident}::RULE, {manifest:?}, dacc_work::Lints::{variant}), {message:?});"
        );
        if rule.known.iter().any(|entry| entry.path == manifest) {
            let message = format!(
                "dacc: the rule {id} records known debt for the member {name} ({manifest}), which inherits the workspace lints — remove the known entry"
            );
            let _ = writeln!(
                out,
                "const _: () = assert!(dacc_work::lints_known_still_needed(&{ident}::RULE, {manifest:?}, dacc_work::Lints::{variant}), {message:?});"
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fail(detail: String) -> ScanError {
        ScanError::parse("rule/r-x.rs", detail)
    }

    fn known(path: &str, measure: usize) -> ScannedKnown {
        ScannedKnown {
            path: path.to_owned(),
            measure,
            discharge: "w-x".to_owned(),
        }
    }

    #[test]
    fn a_graph_rule_records_one_debt_per_manifest() {
        let manifest = "crates/a/Cargo.toml";
        assert!(check_known("lints-inherited", "", &[known(manifest, 1)], &fail).is_ok());
        let error = check_known("lints-inherited", "", &[known(manifest, 2)], &fail)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains(manifest) && error.contains("write 1"),
            "{error}"
        );
        // Другие меры берут любое положительное число: их мера — строки и вхождения.
        assert!(check_known(
            "file-lines",
            "limit=5,test_limit=5",
            &[known("a.rs", 7)],
            &fail
        )
        .is_ok());
    }

    #[test]
    fn a_registry_without_graph_rules_emits_nothing_and_needs_no_snapshot() {
        let rule = ScannedRule {
            id: "r-x".into(),
            file: "rule/r-x.rs".into(),
            measure_kind: "no-mod-rs".into(),
            measure_params: String::new(),
            known: Vec::new(),
            inventory: Vec::new(),
            members: Vec::new(),
            scope: Vec::new(),
            tests: Vec::new(),
        };
        let out = emit_checks(Path::new("/no/such/registry"), &[rule]).unwrap();
        assert!(out.is_empty());
    }
}
