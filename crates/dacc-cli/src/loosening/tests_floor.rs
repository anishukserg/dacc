//! Пол числа прошедших тестов — `tests_floor` в `dacc.toml` (работа w-gate-tests-floor). Пол —
//! нижняя граница числа тестов полного прогона, и он храповик: ввод ключа и подъём ужесточают,
//! снижение и снятие ключа возвращают раннеру дерева, который не запускает тесты, простор — это
//! ручки ослабления. Правило — общее с ёмкостью долга ([`super::limit`]).

use super::limit::{self, Side};
use crate::config::Config;

/// Ручка изменения пола между двумя настройками; пусто — пол не ослаблен.
pub(super) fn knobs(old: &Config, new: &Config) -> Vec<String> {
    limit::knobs("tests_floor", Side::Floor, old.tests_floor, new.tests_floor)
}
