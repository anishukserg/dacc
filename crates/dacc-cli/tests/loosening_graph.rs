//! Мера графа как ручка ослабления (ADR-2026-061 и 068, работа w-rule-lints-inherited): у
//! `LintsInherited` нет параметров, поэтому ослабить правило можно двумя путями — убрать запись
//! правила из `dacc.rules` или записать долг в `dacc.allow` (манифест члена). Оба — прежние
//! ручки, и они сработали на новой мере. Новое правило и снятая запись долга ужесточают. Оба пути
//! держат правило: команда commit (хук commit-msg по индексу) и `msg-check --range`.

mod common;

#[path = "support/loosening.rs"]
mod loosening;
use loosening::{loosens, tightens, Change, ALLOW_PATH, HEADER};

/// Проекция правил с одним правилом `LintsInherited`. Идентификатор тот же `r-env`, что в основе:
/// на него ссылается список долга, который строит `base`.
fn rules() -> String {
    format!("{HEADER}r-env\tlints-inherited\n")
}

/// Правило графа убрано из проекции: ослабление, и ручка называет правило.
#[test]
fn removing_the_graph_rule_is_a_loosening() {
    loosens(
        "graph-removed",
        &rules(),
        &Change::Rules(HEADER),
        "dacc.rules rule removed",
        &["r-env"],
    );
}

/// Долг по манифесту члена записан в `dacc.allow` — существующая ручка; снятие записи ужесточает.
#[test]
fn a_new_manifest_debt_entry_is_a_loosening() {
    let with_manifest =
        format!("{HEADER}r-env\tCargo.toml\t1\tw-dec\nr-env\tsrc/query/a.rs\t3\tw-dec\n");
    loosens(
        "graph-debt-added",
        &rules(),
        &Change::Allow(with_manifest.clone()),
        "dacc.allow entry added",
        &[ALLOW_PATH, "r-env", "Cargo.toml", "(1)"],
    );
    // Контроль: снятие записей долга — ужесточение.
    tightens(
        "graph-debt-removed",
        &rules(),
        &Change::Allow(HEADER.to_owned()),
    );
}

/// Новое правило графа ужесточает: до него проверки не было.
#[test]
fn adding_the_graph_rule_is_free() {
    tightens("graph-added", HEADER, &Change::Rules(&rules()));
}

/// Контроль: правило графа не менялось, добавлено другое — ручек нет, и правило графа не названо.
#[test]
fn an_unchanged_graph_rule_beside_a_new_rule_loosens_nothing() {
    tightens(
        "graph-same",
        &rules(),
        &Change::Rules(&format!("{}r-size\tno-mod-rs\n", rules())),
    );
}
