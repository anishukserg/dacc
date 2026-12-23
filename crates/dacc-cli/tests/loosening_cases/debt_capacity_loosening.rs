//! Ёмкость долга как ручка ослабления (ADR-2026-061 и 065, работа
//! w-debt-capacity): добавление ключа `debt_capacity` ужесточает (было
//! «без предела»), снижение ужесточает, рост и снятие ключа ослабляют и
//! требуют трейлер `Dacc-Loosen`.

use crate::loosening_base::{toml_loosens, toml_tightens, toml_with};

fn toml(capacity: Option<usize>) -> String {
    toml_with("debt_capacity", capacity.map(|n| n.to_string()).as_deref())
}

#[test]
fn a_raised_debt_capacity_is_a_loosening() {
    toml_loosens(
        "cap-raise",
        &toml(Some(5)),
        &toml(Some(8)),
        "debt_capacity raised (5 → 8)",
    );
}

#[test]
fn a_removed_debt_capacity_is_a_loosening() {
    toml_loosens(
        "cap-remove",
        &toml(Some(5)),
        &toml(None),
        "debt_capacity removed (5 → none)",
    );
}

/// Было «без предела»: любой предел сужает, как и снижение заданного.
#[test]
fn adding_or_lowering_the_debt_capacity_is_a_tightening() {
    toml_tightens("cap-add", &toml(None), &toml(Some(5)));
    toml_tightens("cap-lower", &toml(Some(5)), &toml(Some(3)));
}
