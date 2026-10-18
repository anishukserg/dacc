//! `BuildScripts { allowed }` в сборке реестра (решение 68): build-скрипт (`build=yes` в снимке)
//! разрешён только членам, названным в `allowed`. Скан порождает на каждого члена снимка утверждение
//! над `dacc_work::build_script_allowed` с фактом «есть ли у него build-скрипт», а на каждого
//! названного в перечне — над `dacc_work::build_allowance_needed`: разрешение члену без скрипта
//! устарело, и храповик двусторонний. Вердикт выносит компилятор по записи правила.
//!
//! Названный в перечне, но не член снимка — отказ: опечатка или удалённый член выключили бы
//! разрешение молча. У правила нет известного долга (`check_known`): перечень сам есть перечень
//! разрешений.

use std::fmt::Write as _;

use dacc_core::anchor_rules::slug_ident;

use crate::rules::ScannedRule;
use crate::workspace::Member;
use crate::ScanError;

/// Утверждения правила: на каждого члена и на каждое имя перечня.
pub(super) fn checks(
    rule: &ScannedRule,
    allowed: &[String],
    members: &[Member],
    snapshot: &str,
    out: &mut String,
) -> Result<(), ScanError> {
    for name in allowed {
        if !members.iter().any(|member| &member.name == name) {
            return Err(ScanError::parse(
                &rule.file,
                format!(
                    "the rule allows a build script for `{name}`, which is not a member of {snapshot}: fix the name, or run cargo dacc emit workspace if the member is new"
                ),
            ));
        }
    }
    let (ident, id) = (slug_ident(&rule.id), &rule.id);
    let _ = writeln!(
        out,
        "// Only the members named in allowed of {id} have a build script, and each of them has one — the compiler evaluates it."
    );
    for member in members {
        let (name, manifest, has) = (&member.name, member.manifest(), member.build);
        let message = format!(
            "dacc: the rule {id}: the member {name} has a build script (build=yes) and is not named in allowed — remove the build script of {manifest}, or add the member to allowed of the rule"
        );
        let _ = writeln!(
            out,
            "const _: () = assert!(dacc_work::build_script_allowed(&{ident}::RULE, {name:?}, {has}), {message:?});"
        );
        if allowed.iter().any(|allowed| allowed == name) {
            let message = format!(
                "dacc: the rule {id} allows a build script for the member {name} ({manifest}), which has none — remove the member from allowed"
            );
            let _ = writeln!(
                out,
                "const _: () = assert!(dacc_work::build_allowance_needed(&{ident}::RULE, {name:?}, {has}), {message:?});"
            );
        }
    }
    Ok(())
}
