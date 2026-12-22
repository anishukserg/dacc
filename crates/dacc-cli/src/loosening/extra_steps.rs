//! Добавочные шаги калитки — `extra_steps` и `step_<имя>_*` в `dacc.toml`
//! (ADR-2026-082 «Четвёртое», работа w-gate-extra-steps; w-rules-protection сняла различие
//! ужесточения и ослабления). Ключи шагов и закреплённые версии инструментов под защитой, и
//! защита без разбора смысла правки не отличает ужесточение от ослабления: любая правка — ручка.
//! Шаг добавлен или убран, команда изменена, ярус или тайм-аут любой сменён (в том числе новый
//! или снятый предел), закреплённая версия введена, изменена или снята, порядок шагов в списке
//! другой — каждое названо отдельной ручкой. Правка, не меняющая настройку (пробелы, порядок
//! ключей, комментарии `dacc.toml`), свободна. База шага (`step_<имя>_baseline`): снятая или
//! другая — ручка, введённая у шага без базы — ужесточение; рост самого файла базы судит
//! [`super::quality`]. Адаптер (`step_<имя>_adapter`, работа w-transitive-deps-baseline): снятый
//! или другой — ручка, введённый — ужесточение, кроме адаптера, что читает ненулевой код шага как
//! отчёт (`find-dup-defs`): его ввод у существующего шага — ручка.

use crate::config::{Config, ExtraStep};

/// Ручки между двумя настройками: по одной на каждую правку каждого шага.
pub(super) fn knobs(old: &Config, new: &Config) -> Vec<String> {
    let mut out = Vec::new();
    for was in &old.extra_steps {
        match new.extra_steps.iter().find(|step| step.name == was.name) {
            None => out.push(format!("extra step `{}` removed", was.name)),
            Some(now) => step_knobs(was, now, &mut out),
        }
    }
    for now in &new.extra_steps {
        if !old.extra_steps.iter().any(|step| step.name == now.name) {
            out.push(format!("extra step `{}` added", now.name));
        }
    }
    let kept = |config: &Config, other: &Config| -> Vec<String> {
        config
            .extra_steps
            .iter()
            .filter(|step| other.extra_steps.iter().any(|o| o.name == step.name))
            .map(|step| step.name.clone())
            .collect()
    };
    if kept(old, new) != kept(new, old) {
        out.push("extra steps reordered".to_owned());
    }
    out
}

/// Правки одного шага, который есть в обеих настройках.
fn step_knobs(was: &ExtraStep, now: &ExtraStep, out: &mut Vec<String>) {
    let name = &was.name;
    if was.command != now.command {
        out.push(format!(
            "extra step `{name}` command changed ({} → {})",
            was.command.join(" "),
            now.command.join(" ")
        ));
    }
    if now.tier != was.tier {
        let verb = if now.tier > was.tier {
            "lowered"
        } else {
            "raised"
        };
        out.push(format!(
            "extra step `{name}` tier {verb} ({} → {})",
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
        (None, Some(after)) => {
            out.push(format!(
                "extra step `{name}` timeout set (none → {after} s)"
            ));
        }
        (Some(before), Some(after)) if after != before => {
            let verb = if after > before { "raised" } else { "lowered" };
            out.push(format!(
                "extra step `{name}` timeout {verb} ({before} s → {after} s)"
            ));
        }
        _ => {}
    }
    match (&was.version, &now.version) {
        (Some(pin), None) => out.push(format!("extra step `{name}` version pin removed ({pin})")),
        (None, Some(pin)) => out.push(format!("extra step `{name}` version pin set ({pin})")),
        (Some(before), Some(after)) if after != before => {
            out.push(format!(
                "extra step `{name}` version pin changed ({before} → {after})"
            ));
        }
        _ => {}
    }
    // База: снятая или другая — сверка молча отключена или идёт против другого файла;
    // введённая у шага без базы — ужесточение, ручки нет.
    match (&was.baseline, &now.baseline) {
        (Some(path), None) => out.push(format!("extra step `{name}` baseline removed ({path})")),
        (Some(before), Some(after)) if after != before => {
            out.push(format!(
                "extra step `{name}` baseline changed ({before} → {after})"
            ));
        }
        _ => {}
    }
    // Адаптер: снятый или другой — вывод шага разбирается иначе или читается построчно. Адаптер с
    // пустым выводом молча снимает проверку в ярусе коммита (исчезнувшая строка судится только
    // при полном прогоне), так что смена — ослабление; введённый — ужесточение, ручки нет, кроме
    // адаптера, что читает ненулевой код шага как отчёт (`find-dup-defs`): у шага, что был строже
    // (любой код не 0 — отказ), он делает код 1 судом по базе, и тот же коммит может внести в
    // базу новую находку.
    match (was.adapter, now.adapter) {
        (None, Some(adapter)) if !adapter.report_codes().is_empty() => {
            out.push(format!(
                "extra step `{name}` adapter set ({}: it reads an exit code of the step as a report)",
                adapter.word()
            ));
        }
        (Some(adapter), None) => {
            out.push(format!(
                "extra step `{name}` adapter removed ({})",
                adapter.word()
            ));
        }
        (Some(before), Some(after)) if after != before => {
            out.push(format!(
                "extra step `{name}` adapter changed ({} → {})",
                before.word(),
                after.word()
            ));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::extra::{Adapter, StepTier};

    fn step(name: &str) -> ExtraStep {
        ExtraStep {
            name: name.to_owned(),
            command: vec!["true".to_owned()],
            tier: StepTier::Land,
            timeout: Some(60),
            version: Some("tool 1".to_owned()),
            baseline: Some("base.txt".to_owned()),
            adapter: Some(Adapter::CargoMetadata),
        }
    }

    fn step_with(adapter: Adapter) -> ExtraStep {
        ExtraStep {
            adapter: Some(adapter),
            ..step("a")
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
    fn a_removed_or_added_step_loosens() {
        assert_eq!(
            knobs(&with(vec![step("a"), step("b")]), &with(vec![step("a")])),
            ["extra step `b` removed"]
        );
        assert_eq!(knobs(&with(vec![step("a")]), &with(vec![])).len(), 1);
        assert_eq!(
            knobs(&with(vec![step("a")]), &with(vec![step("a"), step("b")])),
            ["extra step `b` added"]
        );
        assert_eq!(
            knobs(&with(vec![]), &with(vec![step("a")])),
            ["extra step `a` added"]
        );
        assert!(edit(|_| {}).is_empty());
        assert!(knobs(&with(vec![]), &with(vec![])).is_empty());
    }

    #[test]
    fn a_changed_order_loosens_and_a_same_order_does_not() {
        let ab = with(vec![step("a"), step("b")]);
        let ba = with(vec![step("b"), step("a")]);
        assert_eq!(knobs(&ab, &ba), ["extra steps reordered"]);
        assert!(knobs(&ab, &ab).is_empty());
        // Добавленный шаг порядок прочих не меняет: ручка одна.
        let acb = with(vec![step("a"), step("c"), step("b")]);
        assert_eq!(knobs(&ab, &acb), ["extra step `c` added"]);
    }

    #[test]
    fn a_new_command_loosens() {
        let knobs = edit(|step| step.command = vec!["echo".to_owned(), "ok".to_owned()]);
        assert_eq!(knobs, ["extra step `a` command changed (true → echo ok)"]);
    }

    #[test]
    fn any_tier_change_loosens() {
        assert_eq!(
            edit(|step| step.tier = StepTier::Nightly),
            ["extra step `a` tier lowered (land → nightly)"]
        );
        assert_eq!(
            edit(|step| step.tier = StepTier::Commit),
            ["extra step `a` tier raised (land → commit)"]
        );
        assert!(edit(|step| step.tier = StepTier::Land).is_empty());
    }

    #[test]
    fn any_timeout_change_loosens() {
        assert_eq!(
            edit(|step| step.timeout = Some(61)),
            ["extra step `a` timeout raised (60 s → 61 s)"]
        );
        assert_eq!(
            edit(|step| step.timeout = None),
            ["extra step `a` timeout removed (60 s → none)"]
        );
        assert_eq!(
            edit(|step| step.timeout = Some(59)),
            ["extra step `a` timeout lowered (60 s → 59 s)"]
        );
        assert!(edit(|step| step.timeout = Some(60)).is_empty());
        // Шаг без предела получил предел: тоже правка.
        let mut limited = step("a");
        limited.timeout = None;
        assert_eq!(
            knobs(&with(vec![limited]), &with(vec![step("a")])),
            ["extra step `a` timeout set (none → 60 s)"]
        );
    }

    #[test]
    fn a_removed_or_changed_baseline_loosens_and_a_new_one_does_not() {
        assert_eq!(
            edit(|step| step.baseline = None),
            ["extra step `a` baseline removed (base.txt)"]
        );
        assert_eq!(
            edit(|step| step.baseline = Some("other.txt".to_owned())),
            ["extra step `a` baseline changed (base.txt → other.txt)"]
        );
        assert!(edit(|step| step.baseline = Some("base.txt".to_owned())).is_empty());
        let mut bare = step("a");
        bare.baseline = None;
        assert!(knobs(&with(vec![bare]), &with(vec![step("a")])).is_empty());
    }

    #[test]
    fn a_removed_adapter_loosens_and_a_new_one_does_not() {
        assert_eq!(
            edit(|step| step.adapter = None),
            ["extra step `a` adapter removed (cargo-metadata)"]
        );
        assert!(edit(|step| step.adapter = Some(Adapter::CargoMetadata)).is_empty());
        let mut bare = step("a");
        bare.adapter = None;
        assert!(knobs(&with(vec![bare]), &with(vec![step("a")])).is_empty());
    }

    #[test]
    fn an_adapter_that_reads_an_exit_code_as_a_report_loosens_when_set_on_a_step() {
        let mut bare = step("a");
        bare.adapter = None;
        assert_eq!(
            knobs(&with(vec![bare.clone()]), &with(vec![step_with(Adapter::FindDupDefs)])),
            ["extra step `a` adapter set (find-dup-defs: it reads an exit code of the step as a report)"]
        );
        // Ввод адаптера, что кода не читает, — ужесточение.
        assert!(knobs(
            &with(vec![bare]),
            &with(vec![step_with(Adapter::CargoDupes)])
        )
        .is_empty());
    }

    #[test]
    fn a_changed_adapter_loosens_in_either_direction() {
        assert_eq!(
            edit(|step| step.adapter = Some(Adapter::CargoDupes)),
            ["extra step `a` adapter changed (cargo-metadata → cargo-dupes)"]
        );
        let mut dupes = step("a");
        dupes.adapter = Some(Adapter::CargoDupes);
        assert_eq!(
            knobs(&with(vec![dupes]), &with(vec![step("a")])),
            ["extra step `a` adapter changed (cargo-dupes → cargo-metadata)"]
        );
    }

    #[test]
    fn any_pin_change_loosens() {
        assert_eq!(
            edit(|step| step.version = Some("tool 2".to_owned())),
            ["extra step `a` version pin changed (tool 1 → tool 2)"]
        );
        assert_eq!(
            edit(|step| step.version = None),
            ["extra step `a` version pin removed (tool 1)"]
        );
        assert!(edit(|step| step.version = Some("tool 1".to_owned())).is_empty());
        let mut loose = step("a");
        loose.version = None;
        assert_eq!(
            knobs(&with(vec![loose]), &with(vec![step("a")])),
            ["extra step `a` version pin set (tool 1)"]
        );
    }
}
