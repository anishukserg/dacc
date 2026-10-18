//! Параметр меры `BuildScripts` как ручка ослабления (ADR-2026-061 и 068, работа
//! w-rule-build-scripts): новое имя в `allowed` — ослабление, потому что build-скрипт у этого члена
//! теперь можно. Ручка называет имя, по одной на каждое добавленное. Убрать имя, переставить имена и
//! добавить правило ничего не разрешают; убрать правило — прежняя ручка. Оба пути держат правило:
//! команда commit (хук commit-msg по индексу) и `msg-check --range`.

mod common;

#[path = "support/loosening.rs"]
mod loosening;
use loosening::{loosens, tightens, Change, HEADER};

/// Проекция правил с одним правилом `BuildScripts`. Идентификатор тот же `r-env`, что в основе: на
/// него ссылается список долга, который строит `base`.
fn rules(allowed: &str) -> String {
    format!("{HEADER}r-env\tbuild-scripts\tallowed={allowed}\n")
}

/// Атака: в перечень добавлен член — ручка называет его; два члена — две ручки.
#[test]
fn adding_an_allowed_member_is_a_loosening() {
    loosens(
        "allowed-added",
        &rules("dacc-doc"),
        &Change::Rules(&rules("dacc-doc;demo-doc")),
        "dacc.rules allowed widened",
        &["r-env", "added `demo-doc`"],
    );
    loosens(
        "allowed-from-empty",
        &rules(""),
        &Change::Rules(&rules("dacc-doc")),
        "dacc.rules allowed widened",
        &["r-env", "added `dacc-doc`"],
    );
    loosens(
        "allowed-swapped",
        &rules("dacc-doc"),
        &Change::Rules(&rules("demo-doc")),
        "dacc.rules allowed widened",
        &["r-env", "added `demo-doc`"],
    );
}

#[test]
fn removing_the_rule_is_a_loosening() {
    loosens(
        "scripts-removed",
        &rules("dacc-doc"),
        &Change::Rules(HEADER),
        "dacc.rules rule removed",
        &["r-env"],
    );
}

/// Контроль: убрать имя, переставить имена и добавить правило — строже или то же самое.
#[test]
fn removing_reordering_and_adding_are_free() {
    tightens(
        "allowed-removed",
        &rules("dacc-doc;demo-doc"),
        &Change::Rules(&rules("dacc-doc")),
    );
    tightens(
        "allowed-emptied",
        &rules("dacc-doc"),
        &Change::Rules(&rules("")),
    );
    tightens(
        "allowed-reordered",
        &rules("dacc-doc;demo-doc"),
        &Change::Rules(&rules("demo-doc;dacc-doc")),
    );
    tightens("scripts-added", HEADER, &Change::Rules(&rules("dacc-doc")));
}
