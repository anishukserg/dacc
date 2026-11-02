//! Замороженный образец реестра в форме 1.1 (ADR-2026-076).
//!
//! Записи всех видов, журнал со всеми видами событий и крейт реестра, каким его
//! собирал бы проект: каждый следующий выпуск 1.x обязан собрать их без правок.
//! Образец — член рабочего пространства, поэтому калитка собирает его в каждом
//! прогоне. Файлы образца не меняются в пределах major: хэш их содержимого
//! держит тест `crates/dacc-cli/tests/frozen_registry.rs`.

// Нестабильные возможности запрещены и в doctest: lints манифеста на них не
// распространяются, а атаки выполняются под RUSTC_BOOTSTRAP (решение 12).
#![doc(test(attr(forbid(unstable_features))))]

// Правила о форме дерева проверяются при сборке крейта (решение 60).
dacc_rules_macro::check_crate!();

pub mod markup;
pub mod taxonomy;

// Порождаются build.rs: модули записей, константы ссылок, списки, константные
// проверки, выводимые номера и статусы, свёртка журнала и снимок рабочего
// пространства.
include!(concat!(env!("OUT_DIR"), "/adr.rs"));
include!(concat!(env!("OUT_DIR"), "/anchors.rs"));
include!(concat!(env!("OUT_DIR"), "/governed.rs"));
include!(concat!(env!("OUT_DIR"), "/rfc.rs"));
include!(concat!(env!("OUT_DIR"), "/derived.rs"));
include!(concat!(env!("OUT_DIR"), "/plan.rs"));
include!(concat!(env!("OUT_DIR"), "/journal.rs"));
include!(concat!(env!("OUT_DIR"), "/commit.rs"));
include!(concat!(env!("OUT_DIR"), "/debt.rs"));
include!(concat!(env!("OUT_DIR"), "/workspace.rs"));

#[cfg(test)]
mod tests {
    use super::*;

    /// Записи каждого вида собраны и перечислены.
    #[test]
    fn every_kind_has_records() {
        assert_eq!(ALL.len(), 6);
        assert_eq!(ALL_SPECS.len(), 2);
        assert_eq!(ALL_THRUSTS.len(), 1);
        assert_eq!(ALL_SLICES.len(), 2);
        assert_eq!(ALL_WORK.len(), 11);
        assert_eq!(ALL_OBLIGATIONS.len(), 3);
        assert_eq!(ALL_LIMITATIONS.len(), 1);
        assert_eq!(ALL_UPGRADES.len(), 1);
        assert_eq!(ALL_INVARIANTS.len(), 4);
        assert_eq!(ALL_REVIEWS.len(), 2);
        assert_eq!(ALL_GUARANTEES.len(), 1);
        assert_eq!(ALL_LEVELS.len(), 2);
        assert_eq!(ALL_ADMISSIONS.len(), 2);
        assert_eq!(ALL_COMPONENTS.len(), 1);
        assert_eq!(ALL_INTAKES.len(), 9);
        assert_eq!(ALL_RULES.len(), 2);
    }

    /// Журнал свёрнут: у каждой работы плана есть состояние, закрыт один срез.
    #[test]
    fn the_journal_folds_into_a_state_for_every_work() {
        assert_eq!(WORK_STATES.len(), ALL_WORK.len());
        assert_eq!(CLOSED_SLICES.len(), 1);
    }
}
