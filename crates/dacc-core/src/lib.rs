//! Shared DACC types: document references, non-empty values, reversibility.
//!
//! The crate holds neither the document schema nor the work schema — only what
//! both layers need. It has no dependencies: both the code-marker attribute and
//! the registry scan (which runs in `build.rs`) depend on it.

// Нестабильные возможности запрещены и в doctest: lints манифеста на них не
// распространяются, а атаки выполняются под RUSTC_BOOTSTRAP (решение 12).
#![doc(test(attr(forbid(unstable_features))))]
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 9 мест на 2026-12-15"
)]
#![cfg_attr(
    test,
    expect(
        clippy::assertions_on_result_states,
        reason = "LINT-DEBT: 2 места на 2026-12-15"
    )
)]
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::indexing_slicing, reason = "LINT-DEBT: 7 мест на 2026-12-15")]
#![cfg_attr(
    test,
    expect(
        clippy::let_underscore_untyped,
        reason = "LINT-DEBT: 1 место на 2026-12-15"
    )
)]
#![expect(
    clippy::missing_errors_doc,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::missing_panics_doc,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::must_use_candidate,
    reason = "LINT-DEBT: 20 мест на 2026-12-15"
)]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    missing_debug_implementations,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(missing_docs, reason = "LINT-DEBT: 24 места на 2026-12-15")]
#![cfg_attr(
    test,
    expect(unreachable_pub, reason = "LINT-DEBT: 1 место на 2026-12-15")
)]

pub mod anchor_rules;
pub mod channel;
pub mod contract;
pub mod date;
pub mod nonempty;
mod optional;
pub mod radius;
pub mod refs;
pub mod taxonomy;

pub use channel::Channel;
pub use nonempty::{NonEmpty, NonEmptyStr};
pub use radius::{BlastRadius, Severity};
pub use refs::{
    AdmissionRef, AdrRef, AnchorId, ComponentRef, DebtRef, DebtStatus, GuaranteeRef, IntakeRef,
    InvariantRef, LevelRef, LimitationRef, MemberRef, ObligationRef, ReviewRef, RfcRef, RuleRef,
    SliceRef, SupersededRef, ThrustRef, UpgradeRef, WorkRef,
};
pub use taxonomy::{axis, Taxon};

/// Дата в const-контексте. Несуществующая дата — ошибка компиляции.
///
/// Допустимость даты проверяет `date::is_valid_ymd` — единый валидатор,
/// которым пользуется и разбор времени журнала (`dacc_journal::time`), поэтому
/// «31 февраля» невозможна ни в реестре, ни в журнале. Само значение
/// раскрывается в `::chrono`, поэтому `chrono` обязан быть зависимостью
/// вызывающего крейта; сам `dacc-core` от него не зависит.
#[macro_export]
macro_rules! date {
    ($y:literal, $m:literal, $d:literal) => {{
        const _: () = assert!(
            $crate::date::is_valid_ymd($y, $m, $d),
            "dacc: некорректная дата"
        );
        match ::chrono::NaiveDate::from_ymd_opt($y, $m, $d) {
            Some(d) => d,
            None => panic!("dacc: некорректная дата"),
        }
    }};
}
