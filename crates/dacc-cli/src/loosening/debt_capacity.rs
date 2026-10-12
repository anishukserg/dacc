//! Ёмкость долга — `debt_capacity` в `dacc.toml` (ADR-2026-065, работа
//! w-debt-capacity). Ключ задаёт потолок числа записей известного долга, и
//! потолок — храповик: добавление ключа там, где его не было, переводит
//! «без предела» в предел и ужесточает; снижение ужесточает. Рост ёмкости и
//! снятие ключа возвращают долгу простор — это ручки ослабления.

use crate::config::Config;

/// Ключ ёмкости в `dacc.toml`; ручки названы им.
const KEY: &str = "debt_capacity";

/// Ручка изменения ёмкости между двумя настройками; пусто — ёмкость не
/// ослаблена (добавлена, снижена или не менялась).
pub(super) fn knobs(old: &Config, new: &Config) -> Vec<String> {
    let Some(was) = old.debt_capacity else {
        return Vec::new();
    };
    match new.debt_capacity {
        Some(now) if now > was => vec![format!("{KEY} raised ({was} → {now})")],
        None => vec![format!("{KEY} removed ({was} → none)")],
        Some(_) => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(capacity: Option<usize>) -> Config {
        Config {
            debt_capacity: capacity,
            ..Config::default()
        }
    }

    #[test]
    fn only_a_raise_or_a_removal_loosens() {
        let knobs = |from, to| knobs(&with(from), &with(to));
        assert_eq!(knobs(Some(5), Some(8)), ["debt_capacity raised (5 → 8)"]);
        assert_eq!(knobs(Some(5), None), ["debt_capacity removed (5 → none)"]);
        assert!(knobs(None, Some(5)).is_empty(), "добавление ужесточает");
        assert!(knobs(Some(5), Some(3)).is_empty(), "снижение ужесточает");
        assert!(knobs(Some(5), Some(5)).is_empty());
        assert!(knobs(None, None).is_empty());
    }
}
