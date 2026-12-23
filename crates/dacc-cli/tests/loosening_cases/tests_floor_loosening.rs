//! Пол числа тестов как ручка ослабления (ADR-2026-061, работа w-gate-tests-floor): ввод ключа
//! `tests_floor` и подъём пола ужесточают, снижение и снятие ослабляют и требуют трейлер
//! `Dacc-Loosen`: пол ниже или без пола возвращает раннеру дерева, не запускающему тесты, простор.

use crate::loosening_base::{toml_loosens, toml_tightens, toml_with};

fn toml(floor: Option<usize>) -> String {
    toml_with("tests_floor", floor.map(|n| n.to_string()).as_deref())
}

#[test]
fn lowering_or_removing_the_tests_floor_is_a_loosening() {
    toml_loosens(
        "tfloor-lower",
        &toml(Some(900)),
        &toml(Some(800)),
        "tests_floor lowered (900 → 800)",
    );
    toml_loosens(
        "tfloor-remove",
        &toml(Some(900)),
        &toml(None),
        "tests_floor removed (900 → none)",
    );
}

#[test]
fn entering_and_raising_the_tests_floor_are_free() {
    toml_tightens("tfloor-enter", &toml(None), &toml(Some(900)));
    toml_tightens("tfloor-raise", &toml(Some(900)), &toml(Some(950)));
}
