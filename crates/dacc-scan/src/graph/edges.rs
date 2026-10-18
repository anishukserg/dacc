//! `BannedEdges { from, to, kinds, reason }` в сборке реестра (решение 68): запрещено ребро зависимости
//! члена `from` от члена `to`. Скан читает рёбра снимка между этими двумя членами и порождает на
//! каждое утверждение над `dacc_work::edge_not_banned`; запрещает ли ребро его вид, решает запись
//! правила, а не скан, поэтому правка перечня видов меняет вердикт без правки порождённого кода.
//!
//! Оба члена обязаны быть в снимке: запрет на отсутствующего члена ничего не запрещает, и опечатка
//! в имени выключила бы правило молча. У запрета ребра нет известного долга (`check_known`): ребро
//! убирают, а правило ослабляют ручкой.

use std::fmt::Write as _;

use dacc_core::anchor_rules::slug_ident;

use crate::rules::ScannedRule;
use crate::workspace::Member;
use crate::ScanError;

/// Член с именем `name` в снимке, иначе отказ с именем члена и снимка.
fn member_named<'a>(
    rule: &ScannedRule,
    members: &'a [Member],
    name: &str,
    snapshot: &str,
) -> Result<&'a Member, ScanError> {
    members
        .iter()
        .find(|member| member.name == name)
        .ok_or_else(|| {
            ScanError::parse(
                &rule.file,
                format!(
                    "the rule bans an edge of `{name}`, which is not a member of {snapshot}: fix the name, or run cargo dacc emit workspace if the member is new"
                ),
            )
        })
}

/// Утверждения правила: по одному на ребро снимка от `from` к `to`.
pub(super) fn checks(
    rule: &ScannedRule,
    (from, to, reason): (&str, &str, &str),
    members: &[Member],
    snapshot: &str,
    out: &mut String,
) -> Result<(), ScanError> {
    let origin = member_named(rule, members, from, snapshot)?;
    member_named(rule, members, to, snapshot)?;
    let (ident, id, manifest) = (slug_ident(&rule.id), &rule.id, origin.manifest());
    let mut first = true;
    for dep in origin.deps.iter().filter(|dep| dep.name == to) {
        if first {
            first = false;
            let _ = writeln!(
                out,
                "// The edge {from} -> {to} is not banned by {id} in any kind the snapshot gives it — the compiler evaluates it."
            );
        }
        let (variant, kind) = (dep.kind.variant(), dep.kind.shown());
        let message = format!(
            "dacc: the rule {id} bans the {kind} dependency {from} -> {to}: {reason} — remove the dependency from {manifest}, or narrow or remove the rule"
        );
        let _ = writeln!(
            out,
            "const _: () = assert!(dacc_work::edge_not_banned(&{ident}::RULE, {from:?}, {to:?}, dacc_work::DepKind::{variant}), {message:?});"
        );
    }
    Ok(())
}
