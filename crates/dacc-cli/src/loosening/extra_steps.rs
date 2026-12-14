//! Добавочные шаги калитки — `extra_steps` и `step_<имя>_*` в `dacc.toml`
//! (ADR-2026-082 «Четвёртое», работа w-gate-extra-steps). Ключи шагов и
//! закреплённые версии инструментов под защитой, и защита без разбора смысла
//! правки не отличила бы ужесточение от ослабления, поэтому ручки названы по
//! тому, что шаг перестаёт проверять: шаг убран из списка, команда изменена,
//! ярус понижен (commit → land → nightly: шаг идёт реже), тайм-аут вырос или
//! снят, закреплённая версия изменена или снята. Добавление шага, закрепление
//! версии, повышение яруса и уменьшение тайм-аута ужесточают и свободны.

use crate::config::{Config, ExtraStep};

/// Ручки между двумя настройками: по одной на каждое ослабление каждого шага,
/// бывшего в прежней настройке.
pub(super) fn knobs(old: &Config, new: &Config) -> Vec<String> {
    let mut out = Vec::new();
    for was in &old.extra_steps {
        match new.extra_steps.iter().find(|step| step.name == was.name) {
            None => out.push(format!("extra step `{}` removed", was.name)),
            Some(now) => step_knobs(was, now, &mut out),
        }
    }
    out
}

/// Ослабления одного шага, который есть в обеих настройках.
fn step_knobs(was: &ExtraStep, now: &ExtraStep, out: &mut Vec<String>) {
    let name = &was.name;
    if was.command != now.command {
        out.push(format!(
            "extra step `{name}` command changed ({} → {})",
            was.command.join(" "),
            now.command.join(" ")
        ));
    }
    if now.tier > was.tier {
        out.push(format!(
            "extra step `{name}` tier lowered ({} → {})",
            was.tier.word(),
            now.tier.word()
        ));
    }
    match (was.timeout, now.timeout) {
        (Some(before), None) => {
            out.push(format!(
                "extra step `{name}` timeout removed ({before} s → none)"
            ));
        }
        (Some(before), Some(after)) if after > before => {
            out.push(format!(
                "extra step `{name}` timeout raised ({before} s → {after} s)"
            ));
        }
        _ => {}
    }
    if let Some(pin) = &was.version {
        match &now.version {
            None => out.push(format!("extra step `{name}` version pin removed ({pin})")),
            Some(after) if after != pin => {
                out.push(format!(
                    "extra step `{name}` version pin changed ({pin} → {after})"
                ));
            }
            Some(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::extra::StepTier;

    fn step(name: &str) -> ExtraStep {
        ExtraStep {
            name: name.to_owned(),
            command: vec!["true".to_owned()],
            tier: StepTier::Land,
            timeout: Some(60),
            version: Some("tool 1".to_owned()),
        }
    }

    fn with(steps: Vec<ExtraStep>) -> Config {
        Config {
            extra_steps: steps,
            ..Config::default()
        }
    }

    /// Правка шага `a`: ручки между прежним и изменённым шагом.
    fn edit(change: impl FnOnce(&mut ExtraStep)) -> Vec<String> {
        let mut after = step("a");
        change(&mut after);
        knobs(&with(vec![step("a")]), &with(vec![after]))
    }

    #[test]
    fn a_removed_step_loosens_and_an_added_one_does_not() {
        assert_eq!(
            knobs(&with(vec![step("a"), step("b")]), &with(vec![step("a")])),
            ["extra step `b` removed"]
        );
        assert_eq!(knobs(&with(vec![step("a")]), &with(vec![])).len(), 1);
        assert!(knobs(&with(vec![step("a")]), &with(vec![step("a"), step("b")])).is_empty());
        assert!(knobs(&with(vec![]), &with(vec![step("a")])).is_empty());
        assert!(edit(|_| {}).is_empty());
    }

    #[test]
    fn a_new_command_loosens() {
        let knobs = edit(|step| step.command = vec!["echo".to_owned(), "ok".to_owned()]);
        assert_eq!(knobs, ["extra step `a` command changed (true → echo ok)"]);
    }

    #[test]
    fn only_a_lowered_tier_loosens() {
        assert_eq!(
            edit(|step| step.tier = StepTier::Nightly),
            ["extra step `a` tier lowered (land → nightly)"]
        );
        assert!(edit(|step| step.tier = StepTier::Commit).is_empty());
        assert!(edit(|step| step.tier = StepTier::Land).is_empty());
    }

    #[test]
    fn only_a_longer_or_removed_timeout_loosens() {
        assert_eq!(
            edit(|step| step.timeout = Some(61)),
            ["extra step `a` timeout raised (60 s → 61 s)"]
        );
        assert_eq!(
            edit(|step| step.timeout = None),
            ["extra step `a` timeout removed (60 s → none)"]
        );
        assert!(edit(|step| step.timeout = Some(59)).is_empty());
        // Шаг без предела получил предел: ужесточение.
        let mut limited = step("a");
        limited.timeout = None;
        assert!(knobs(&with(vec![limited]), &with(vec![step("a")])).is_empty());
    }

    #[test]
    fn a_changed_or_removed_pin_loosens_and_a_new_pin_does_not() {
        assert_eq!(
            edit(|step| step.version = Some("tool 2".to_owned())),
            ["extra step `a` version pin changed (tool 1 → tool 2)"]
        );
        assert_eq!(
            edit(|step| step.version = None),
            ["extra step `a` version pin removed (tool 1)"]
        );
        let mut loose = step("a");
        loose.version = None;
        assert!(knobs(&with(vec![loose]), &with(vec![step("a")])).is_empty());
    }
}
