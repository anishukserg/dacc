//! Параметр меры `RequiredAttr` как ручка ослабления (ADR-2026-061 и 068, работа
//! w-rule-required-attr): атрибут называет правило целиком, и направление его смены не
//! доказывается — любая смена токенов ослабляет и требует трейлер `Dacc-Loosen`, как и новая
//! запись известного долга корня. Тот же атрибут в другой раскладке пробелов — не смена. Оба
//! пути держат правило: команда commit (хук commit-msg по индексу) и `msg-check --range`.

mod common;

#[path = "support/loosening.rs"]
mod loosening;
use loosening::{loosens, tightens, Change, ALLOW_PATH, HEADER};

const UNWRAP: &str = "#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]";

/// Проекция правил с одним правилом `RequiredAttr`. Идентификатор тот же `r-env`, что в основе:
/// на него ссылается список долга, который строит `base`. Запятые атрибута экранированы.
fn rules(attr: &str) -> String {
    format!(
        "{HEADER}r-env\trequired-attr\tattr={}\n",
        attr.replace(',', "\\,")
    )
}

#[test]
fn a_changed_attribute_is_a_loosening() {
    let from = rules(UNWRAP);
    for (name, attr) in [
        (
            "attr-plain",
            "#![deny(clippy::unwrap_used, clippy::expect_used)]",
        ),
        (
            "attr-forbid",
            "#![cfg_attr(not(test), forbid(clippy::unwrap_used, clippy::expect_used))]",
        ),
        (
            "attr-more",
            "#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic))]",
        ),
        (
            "attr-fewer",
            "#![cfg_attr(not(test), deny(clippy::unwrap_used))]",
        ),
        ("attr-other", "#![forbid(unsafe_code)]"),
    ] {
        loosens(
            name,
            &from,
            &Change::Rules(&rules(attr)),
            "dacc.rules attr changed",
            &["r-env", "cfg_attr(not(test),deny(clippy::unwrap_used"],
        );
    }
}

/// Обратный переход тоже ослабляет: «строже» у атрибута не сравнить, и атрибут с большим числом
/// lint-ов не считается строже меньшего.
#[test]
fn the_opposite_change_of_the_attribute_is_a_loosening_too() {
    loosens(
        "attr-back",
        &rules("#![cfg_attr(not(test), deny(clippy::unwrap_used))]"),
        &Change::Rules(&rules(UNWRAP)),
        "dacc.rules attr changed",
        &[
            "r-env",
            "`#![cfg_attr(not(test),deny(clippy::unwrap_used))]`",
        ],
    );
}

/// Тот же атрибут, записанный иначе, правило не ослабляет: сравниваются токены.
#[test]
fn the_same_attribute_in_another_layout_is_not_a_loosening() {
    let from = rules(UNWRAP);
    for (name, attr) in [
        (
            "layout-tight",
            "#![cfg_attr(not(test),deny(clippy::unwrap_used,clippy::expect_used))]",
        ),
        (
            "layout-lines",
            "#![cfg_attr(\n  not(test),\n  deny(clippy::unwrap_used, clippy::expect_used)\n)]",
        ),
    ] {
        // Перенос строки в проекции записывается экранированием, поэтому правим текст целиком.
        let to = format!(
            "{HEADER}r-env\trequired-attr\tattr={}\n",
            attr.replace(',', "\\,").replace('\n', "\\n")
        );
        tightens(name, &from, &Change::Rules(&to));
    }
}

/// Новая запись известного долга корня — существующая ручка `dacc.allow`: корень без атрибута
/// записан в долг, и это ослабление; снятие записи ужесточает.
#[test]
fn a_new_known_debt_entry_for_a_root_is_a_loosening() {
    let from = rules(UNWRAP);
    let with_root =
        format!("{HEADER}r-env\tsrc/query/a.rs\t3\tw-dec\nr-env\tsrc/lib.rs\t1\tw-dec\n");
    loosens(
        "attr-debt-added",
        &from,
        &Change::Allow(with_root),
        "dacc.allow entry added",
        &[ALLOW_PATH, "r-env", "src/lib.rs", "(1)"],
    );
    tightens(
        "attr-debt-removed",
        &from,
        &Change::Allow(HEADER.to_owned()),
    );
}

/// Смена вида меры в обе стороны — ослабление.
#[test]
fn a_change_between_an_attribute_rule_and_a_forbidden_rule_is_a_loosening() {
    let attr = rules(UNWRAP);
    let forbidden = format!(
        "{HEADER}r-env\tforbidden-pattern\tpattern=unwrap,scope=src/**,production_only=true\n"
    );
    loosens(
        "kind-to-forbidden",
        &attr,
        &Change::Rules(&forbidden),
        "dacc.rules measure changed",
        &["r-env", "required-attr -> forbidden-pattern"],
    );
    loosens(
        "kind-to-attr",
        &forbidden,
        &Change::Rules(&attr),
        "dacc.rules measure changed",
        &["r-env", "forbidden-pattern -> required-attr"],
    );
}
