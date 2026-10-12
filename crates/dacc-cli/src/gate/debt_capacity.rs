//! Ёмкость долга (ADR-2026-065, работа w-debt-capacity): `debt_capacity` в
//! `dacc.toml` ограничивает число записей `known` всех `rule!` реестра.
//! Превышение — отказ калитки с кодом `debt-over-capacity`. Нет ключа — нет
//! проверки: ключ как условие уровня L3 судит работа уровней, а не этот шаг.
//!
//! Долг считает одна функция, [`known_debt`]: записи `known` читает скан
//! реестра — тот же вход, из которого `emit rules` порождает `dacc.allow`.
//! Калитка и `cargo dacc status` зовут её же, поэтому их числа не расходятся.

use super::{fail, Fail, Gate};
use crate::code;
use crate::config::Config;
use std::path::Path;

/// Число записей известного долга во всех `rule!` реестра дерева.
pub(crate) fn known_debt(tree: &Path, config: &Config) -> Result<usize, String> {
    dacc_scan::rules::scan_rules(&tree.join(&config.doc))
        .map(|rules| rules.iter().map(|rule| rule.known.len()).sum())
        .map_err(|error| format!("rule records: {error}"))
}

/// Отказ, если долга больше ёмкости: `Some(текст)`; в пределах — `None`.
pub(crate) fn excess(known: usize, capacity: usize) -> Option<String> {
    (known > capacity)
        .then(|| format!("rules: known debt {known} exceeds debt_capacity {capacity}"))
}

/// Строка статуса: долг и ёмкость, если ключ задан; без ключа — только долг.
fn status_line(known: usize, capacity: Option<usize>) -> String {
    match capacity {
        Some(capacity) => format!("known debt {known} of {capacity}"),
        None => format!("known debt {known}, no debt_capacity set"),
    }
}

/// Долг для `cargo dacc status`: строка текстового ответа (нет её, когда
/// долга и ёмкости нет — чистое дерево не шумит) и значение поля `debt` в
/// JSON. Число то же, что судит калитка.
pub(crate) fn status(tree: &Path, config: &Config) -> (Option<String>, String) {
    let capacity = config.debt_capacity;
    let json_capacity = capacity.map_or("null".to_owned(), |n| n.to_string());
    match known_debt(tree, config) {
        Ok(known) => (
            (known > 0 || capacity.is_some()).then(|| status_line(known, capacity)),
            format!("{{\"known\": {known}, \"capacity\": {json_capacity}}}"),
        ),
        Err(problem) => (
            Some(format!("known debt cannot be counted ({problem})")),
            format!("{{\"known\": null, \"capacity\": {json_capacity}}}"),
        ),
    }
}

impl Gate {
    /// Долг в пределах ёмкости; ключа нет — шаг ничего не судит.
    pub(super) fn debt_capacity(&self) -> Result<(), Fail> {
        let Some(capacity) = self.config.debt_capacity else {
            return Ok(());
        };
        let known = known_debt(&self.tree, &self.config)
            .map_err(|problem| fail(format!("rules: {problem}")))?;
        match excess(known, capacity) {
            None => Ok(()),
            Some(step) => Err(Fail {
                step,
                refusal: code::DEBT_OVER_CAPACITY,
                exit_code: 1,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_capacity_is_an_inclusive_ceiling() {
        assert_eq!(excess(3, 3), None);
        assert_eq!(excess(0, 0), None);
        let text = excess(4, 3).expect("превышение");
        assert!(
            text.contains("known debt 4 exceeds debt_capacity 3"),
            "{text}"
        );
    }

    #[test]
    fn the_status_line_names_the_count_and_the_capacity() {
        assert_eq!(status_line(3, Some(5)), "known debt 3 of 5");
        assert_eq!(status_line(3, None), "known debt 3, no debt_capacity set");
    }
}
