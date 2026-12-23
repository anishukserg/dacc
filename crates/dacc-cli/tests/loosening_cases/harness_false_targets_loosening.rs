//! Цели `harness = false` как ручка ослабления (ADR-2026-061, работа w-nextest-harness-silent):
//! имя в `harness_false_targets` пускает цель на шаг тестов без проверки, что она отвечает на
//! `--list`, поэтому новое имя ослабляет и требует трейлер `Dacc-Loosen`, а снятие имени
//! ужесточает: цель без имени отказывает шаг тестов.

use crate::loosening_base::{toml_loosens, toml_tightens, toml_with};

const KEY: &str = "harness_false_targets";

#[test]
fn adding_a_name_is_a_loosening() {
    toml_loosens(
        "hft-enter",
        &toml_with(KEY, None),
        &toml_with(KEY, Some("bench")),
        "harness_false_targets widened: bench",
    );
    toml_loosens(
        "hft-add",
        &toml_with(KEY, Some("bench")),
        &toml_with(KEY, Some("bench wal")),
        "harness_false_targets widened: wal",
    );
    // Точное имя `член/вид/цель` — самая узкая запись; замена её именем `член/цель` или голым
    // именем расширяет охват на одноимённые цели другого вида и других членов и судится как
    // добавление нового имени.
    toml_loosens(
        "hft-bare",
        &toml_with(KEY, Some("a/bench")),
        &toml_with(KEY, Some("bench")),
        "harness_false_targets widened: bench",
    );
    toml_loosens(
        "hft-kind",
        &toml_with(KEY, Some("a/test/t")),
        &toml_with(KEY, Some("a/t")),
        "harness_false_targets widened: a/t",
    );
}

#[test]
fn removing_a_name_is_free() {
    toml_tightens(
        "hft-remove",
        &toml_with(KEY, Some("bench wal")),
        &toml_with(KEY, Some("bench")),
    );
    toml_tightens(
        "hft-drop",
        &toml_with(KEY, Some("bench")),
        &toml_with(KEY, None),
    );
}
