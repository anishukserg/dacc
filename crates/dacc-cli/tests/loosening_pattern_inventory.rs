//! Параметры меры `PatternInventory` и её закрепления как ручки ослабления (ADR-2026-061 и 068,
//! работа w-rule-pattern-inventory): режим из `exact` в `ratchet-down`, область уже (исправлено
//! работой w-scope-knob-direction), шаблон, что ловит меньше, `production_only` из false в true —
//! ручки меры в `dacc.rules`; выросшее число закрепления и новое закрепление — ручки
//! `dacc.allow`, потому что в режиме `exact` новое вхождение в инвентарь есть именно рост числа.
//! Обратные шаги ужесточают и трейлера не требуют. Оба пути держат правило: команда commit (хук
//! commit-msg по индексу) и `msg-check --range`.
#![expect(clippy::format_collect, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;

#[path = "support/loosening.rs"]
mod loosening;
use loosening::{loosens, tightens, Change, ALLOW_PATH, HEADER};

/// Проекция правил с одним правилом `PatternInventory`. Идентификатор тот же `r-env`, что в
/// основе: на него ссылается список закреплений, который строит `base`.
fn rules(pattern: &str, scope: &str, production_only: bool, mode: &str) -> String {
    format!(
        "{HEADER}r-env\tpattern-inventory\tpattern={pattern},scope={scope},production_only={production_only},mode={mode}\n"
    )
}

const SCOPE: &str = "src/ffi/**;src/io/**;!src/ffi/gen/**";

fn exact() -> String {
    rules("unsafe {", SCOPE, true, "exact")
}

/// Закрепление основы: один файл `src/query/a.rs`; запись списка закреплений члена `a`.
fn pins(entries: &[(&str, usize)]) -> String {
    let lines: String = entries
        .iter()
        .map(|(path, count)| format!("r-env\t{path}\t{count}\tinventory\n"))
        .collect();
    format!("{HEADER}{lines}")
}

#[test]
fn relaxing_exact_to_ratchet_down_is_a_loosening_and_tightening_it_back_is_not() {
    let down = rules("unsafe {", SCOPE, true, "ratchet-down");
    loosens(
        "mode-relaxed",
        &exact(),
        &Change::Rules(&down),
        "dacc.rules mode relaxed",
        &["r-env", "`exact` -> `ratchet-down`"],
    );
    tightens("mode-tightened", &down, &Change::Rules(&exact()));
}

#[test]
fn a_narrower_scope_a_looser_pattern_and_production_only_are_loosenings() {
    // Область — где правило действует (решение 68): меньше кода под правилом — мягче.
    loosens(
        "inventory-scope",
        &exact(),
        &Change::Rules(&rules(
            "unsafe {",
            &format!("{SCOPE};!src/io/old/**"),
            true,
            "exact",
        )),
        "dacc.rules scope narrowed",
        &["r-env", "added the exclusion `src/io/old/**`"],
    );
    loosens(
        "inventory-include",
        &exact(),
        &Change::Rules(&rules(
            "unsafe {",
            "src/ffi/**;!src/ffi/gen/**",
            true,
            "exact",
        )),
        "dacc.rules scope narrowed",
        &["r-env", "removed `src/io/**`"],
    );
    loosens(
        "inventory-rewritten",
        &exact(),
        &Change::Rules(&rules(
            "unsafe {",
            "src/ffi/**;src/io/*;!src/ffi/gen/**",
            true,
            "exact",
        )),
        "dacc.rules scope changed",
        &["r-env", "removed `src/io/**`", "added `src/io/*`"],
    );
    loosens(
        "inventory-pattern",
        &exact(),
        &Change::Rules(&rules("unsafe fn", SCOPE, true, "exact")),
        "dacc.rules pattern changed",
        &["r-env", "`unsafe{` -> `unsafe fn`"],
    );
    loosens(
        "inventory-production-only",
        &rules("unsafe {", SCOPE, false, "exact"),
        &Change::Rules(&exact()),
        "dacc.rules production_only enabled",
        &["r-env", "false -> true"],
    );
}

#[test]
fn a_wider_scope_a_stricter_pattern_and_production_only_off_are_free() {
    tightens(
        "inventory-wide",
        &exact(),
        &Change::Rules(&rules(
            "unsafe {",
            &format!("{SCOPE};src/other/**"),
            true,
            "exact",
        )),
    );
    tightens(
        "inventory-exclusion-removed",
        &exact(),
        &Change::Rules(&rules("unsafe {", "src/ffi/**;src/io/**", true, "exact")),
    );
    tightens(
        "inventory-shorter-pattern",
        &exact(),
        &Change::Rules(&rules("unsafe", SCOPE, true, "exact")),
    );
    tightens(
        "inventory-production-off",
        &exact(),
        &Change::Rules(&rules("unsafe {", SCOPE, false, "exact")),
    );
}

/// Выросшее число закрепления — рост допуска: в режиме `exact` это и есть новое вхождение. Ручка
/// прежняя, `dacc.allow`: инвентарь не заводит второй путь к тому же ослаблению.
#[test]
fn a_raised_pin_is_a_loosening_in_both_modes_and_a_lowered_one_is_not() {
    for mode in ["exact", "ratchet-down"] {
        let from = rules("unsafe {", SCOPE, true, mode);
        loosens(
            &format!("pin-raised-{mode}"),
            &from,
            &Change::Allow(pins(&[("src/query/a.rs", 4)])),
            "dacc.allow measure raised",
            &[ALLOW_PATH, "r-env", "src/query/a.rs", "3 -> 4"],
        );
        tightens(
            &format!("pin-lowered-{mode}"),
            &from,
            &Change::Allow(pins(&[("src/query/a.rs", 2)])),
        );
    }
}

/// Новый закреплённый файл — новый допуск: ручка `dacc.allow entry added`, а снятое закрепление
/// ужесточает.
#[test]
fn a_new_pinned_file_is_a_loosening_and_a_removed_pin_is_not() {
    let from = exact();
    loosens(
        "pin-added",
        &from,
        &Change::Allow(pins(&[("src/query/a.rs", 3), ("src/ffi/raw.rs", 1)])),
        "dacc.allow entry added",
        &[ALLOW_PATH, "r-env", "src/ffi/raw.rs", "(1)"],
    );
    tightens("pin-removed", &from, &Change::Allow(pins(&[])));
}

/// Смена вида меры между инвентарём и запретом шаблона — ослабление в обе стороны.
#[test]
fn a_change_between_an_inventory_rule_and_a_forbidden_rule_is_a_loosening() {
    let forbidden = format!(
        "{HEADER}r-env\tforbidden-pattern\tpattern=unsafe {{,scope={SCOPE},production_only=true\n"
    );
    loosens(
        "kind-to-forbidden",
        &exact(),
        &Change::Rules(&forbidden),
        "dacc.rules measure changed",
        &["r-env", "pattern-inventory -> forbidden-pattern"],
    );
    loosens(
        "kind-to-inventory",
        &forbidden,
        &Change::Rules(&exact()),
        "dacc.rules measure changed",
        &["r-env", "forbidden-pattern -> pattern-inventory"],
    );
}
