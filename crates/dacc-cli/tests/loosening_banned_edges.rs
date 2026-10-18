//! Параметры меры `BannedEdges` как ручки ослабления (ADR-2026-061 и 068, работа
//! w-rule-banned-edges): новое разрешённое ребро — ослабление. Его даёт другая пара `from`, `to`
//! (старое ребро свободно целиком), меньше запрещённых видов и исчезнувшее правило; уточнение
//! причины, больше видов и новое правило ничего не разрешают. Оба пути держат правило: команда
//! commit (хук commit-msg по индексу) и `msg-check --range`.

mod common;

#[path = "support/loosening.rs"]
mod loosening;
use loosening::{loosens, tightens, Change, HEADER};

/// Проекция правил с одним правилом `BannedEdges`. Идентификатор тот же `r-env`, что в основе: на
/// него ссылается список долга, который строит `base`. Перечень видов пуст — запрещены все.
fn rules(from: &str, to: &str, kinds: &str, reason: &str) -> String {
    format!("{HEADER}r-env\tbanned-edges\tfrom={from},to={to},kinds={kinds},reason={reason}\n")
}

fn base() -> String {
    rules("dacc-core", "dacc-cli", "", "the core stays below the tool")
}

/// Атака: правило перенесено на другую пару — прежнее ребро теперь можно, и ручка называет оба.
#[test]
fn a_different_edge_is_a_loosening() {
    for (name, from, to) in [
        ("edge-from", "dacc-scan", "dacc-cli"),
        ("edge-to", "dacc-core", "dacc-work"),
    ] {
        loosens(
            name,
            &base(),
            &Change::Rules(&rules(from, to, "", "the core stays below the tool")),
            "dacc.rules edge changed",
            &[
                "r-env",
                "`dacc-core -> dacc-cli`",
                &format!("`{from} -> {to}`"),
            ],
        );
    }
}

/// Атака: запрещены не все виды, а часть — остальные разрешены; ручка называет прежний и новый
/// перечень.
#[test]
fn narrowing_the_kinds_is_a_loosening() {
    loosens(
        "kinds-from-all",
        &base(),
        &Change::Rules(&rules(
            "dacc-core",
            "dacc-cli",
            "normal;build",
            "the core stays below the tool",
        )),
        "dacc.rules kinds narrowed",
        &["r-env", "`normal, build, dev` -> `normal, build`"],
    );
    loosens(
        "kinds-swapped",
        &rules("dacc-core", "dacc-cli", "normal", "why"),
        &Change::Rules(&rules("dacc-core", "dacc-cli", "dev", "why")),
        "dacc.rules kinds narrowed",
        &["r-env", "`normal` -> `dev`"],
    );
}

#[test]
fn removing_the_rule_is_a_loosening() {
    loosens(
        "edge-removed",
        &base(),
        &Change::Rules(HEADER),
        "dacc.rules rule removed",
        &["r-env"],
    );
}

/// Контроль: больше запрещённых видов, то же правило другими словами и новое правило — строже.
#[test]
fn widening_rewording_and_adding_are_free() {
    tightens(
        "kinds-widened",
        &rules("dacc-core", "dacc-cli", "dev", "why"),
        &Change::Rules(&rules("dacc-core", "dacc-cli", "dev;normal", "why")),
    );
    tightens(
        "kinds-to-all",
        &rules("dacc-core", "dacc-cli", "dev", "why"),
        &Change::Rules(&rules("dacc-core", "dacc-cli", "", "why")),
    );
    tightens(
        "reworded",
        &base(),
        &Change::Rules(&rules(
            "dacc-core",
            "dacc-cli",
            "",
            "kept below the tool by decision",
        )),
    );
    tightens("edge-added", HEADER, &Change::Rules(&base()));
}
