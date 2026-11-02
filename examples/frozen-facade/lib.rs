//! Замороженный образец реестра на одном фасаде (ADR-2026-076).
//!
//! Образец держит форму, а не варианты перечислений: их держит `examples/frozen-registry`.
//! Реестр зависит только от `dacc` и `chrono`, `build.rs` зовёт `dacc::emit_registry` и
//! `dacc::emit_markup`, а `lib.rs` подключает всё порождённое одной строкой. Записи пишутся
//! `dacc::…` и `use dacc::{…}`, разметка кода — `dacc::doc_anchor` и `dacc::governed_by`.
//! Каждый следующий выпуск 1.x обязан собрать образец без правок. Образец — член рабочего
//! пространства, поэтому калитка собирает его в каждом прогоне. Файлы образца не меняются в
//! пределах major: хэш их содержимого держит тест `crates/dacc-cli/tests/frozen_registry.rs`.

// Нестабильные возможности запрещены и в doctest: lints манифеста на них не
// распространяются, а атаки выполняются под RUSTC_BOOTSTRAP (решение 12).
#![doc(test(attr(forbid(unstable_features))))]

// Правила о форме дерева проверяются при сборке крейта (решение 60).
dacc::check_crate!();

pub mod markup;
pub mod taxonomy;

// Порождается build.rs: один файл подключает всё порождённое, и новый порождаемый файл
// этой строки не меняет.
include!(concat!(env!("OUT_DIR"), "/dacc-registry.rs"));

#[cfg(test)]
mod tests {
    use super::*;

    /// Записи каждого вида собраны и перечислены.
    #[test]
    fn every_kind_has_records() {
        assert_eq!(ALL.len(), 1);
        assert_eq!(ALL_SPECS.len(), 1);
        assert_eq!(ALL_THRUSTS.len(), 1);
        assert_eq!(ALL_SLICES.len(), 2);
        assert_eq!(ALL_WORK.len(), 3);
        assert_eq!(ALL_OBLIGATIONS.len(), 1);
        assert_eq!(ALL_LIMITATIONS.len(), 1);
        assert_eq!(ALL_UPGRADES.len(), 1);
        assert_eq!(ALL_INVARIANTS.len(), 1);
        assert_eq!(ALL_REVIEWS.len(), 1);
        assert_eq!(ALL_GUARANTEES.len(), 1);
        assert_eq!(ALL_LEVELS.len(), 1);
        assert_eq!(ALL_ADMISSIONS.len(), 1);
        assert_eq!(ALL_COMPONENTS.len(), 1);
        assert_eq!(ALL_INTAKES.len(), 1);
        assert_eq!(ALL_RULES.len(), 1);
    }

    /// Журнал свёрнут: у каждой работы плана есть состояние, закрыт один срез.
    #[test]
    fn the_journal_folds_into_a_state_for_every_work() {
        assert_eq!(WORK_STATES.len(), ALL_WORK.len());
        assert_eq!(CLOSED_SLICES.len(), 1);
    }

    /// Разметка кода собрана: якоря названы константами, маркер названного решения — в таблице.
    #[test]
    fn the_code_markup_is_collected() {
        assert_eq!(anchor::facade_attack.as_str(), "facade-attack");
        assert_eq!(anchor::facade_control.as_str(), "facade-control");
        assert_eq!(governed::GOVERNED.len(), 1);
    }
}
