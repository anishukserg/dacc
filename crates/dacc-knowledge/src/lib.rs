//! The knowledge layer: what was decided and why.

// Нестабильные возможности запрещены и в doctest: lints манифеста на них не
// распространяются, а атаки выполняются под RUSTC_BOOTSTRAP (решение 12).
#![doc(test(attr(forbid(unstable_features))))]
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(clippy::indexing_slicing, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::manual_assert, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::missing_panics_doc,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(
    clippy::must_use_candidate,
    reason = "LINT-DEBT: 13 мест на 2026-12-15"
)]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::return_self_not_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    missing_debug_implementations,
    reason = "LINT-DEBT: 4 места на 2026-12-15"
)]
#![expect(missing_docs, reason = "LINT-DEBT: 38 мест на 2026-12-15")]

// Правила о форме дерева проверяются при сборке крейта (решение 60, работа w-file-size-rule).
dacc_rules_macro::check_crate!();

pub mod attacks;
pub mod commit_sha;
pub mod guarantee_attacks;
mod optional;
pub mod record_attacks;
pub mod review_attacks;
pub mod schema;
pub use commit_sha::CommitSha;
#[doc(hidden)]
pub use dacc_core::__optional_section;
pub use optional::{
    ArchitectureDecisionOptional, DomainSpecificationOptional, InvariantOptional, ReviewOptional,
};
pub use schema::{
    ArchitectureDecision, Breaking, DocStatus, DomainSpecification, Enforced, Finding,
    FindingState, Guarantee, Invariant, InvariantStatus, Review, ReviewLink, Reviewed, Reviewer,
};

/// Регистрация решения. Идентификатор — имя файла (`adr-2026-001.rs` для
/// `adr-2026-001`): скан отвергает имя, не являющееся slug, поэтому два
/// решения с одним идентификатором в одном каталоге невыразимы.
///
/// Необязательные поля, когда они есть, пишутся после обязательных секцией
/// `; поле: значение`; запись без секции собирается с умолчаниями (ADR-2026-076).
#[macro_export]
macro_rules! adr {
    ($($field:ident : $value:expr),* $(,)? $(; $($opt:ident : $optv:expr),* $(,)?)?) => {
        /// Запись решения этого файла.
        pub static DECISION: $crate::ArchitectureDecision = $crate::ArchitectureDecision {
            $($field: $value,)*
            optional: $crate::__optional_section!($crate::ArchitectureDecisionOptional; $($($opt: $optv),*)?),
        };
    };
}

/// Регистрация доменной спецификации. Идентификатор — имя файла
/// (`rfc-2026-001.rs` для `rfc-2026-001`).
///
/// Необязательные поля, когда они есть, пишутся после обязательных секцией
/// `; поле: значение`; запись без секции собирается с умолчаниями (ADR-2026-076).
#[macro_export]
macro_rules! rfc {
    ($($field:ident : $value:expr),* $(,)? $(; $($opt:ident : $optv:expr),* $(,)?)?) => {
        /// Запись спецификации этого файла.
        pub static SPEC: $crate::DomainSpecification = $crate::DomainSpecification {
            $($field: $value,)*
            optional: $crate::__optional_section!($crate::DomainSpecificationOptional; $($($opt: $optv),*)?),
        };
    };
}

/// Регистрация инварианта. Файл обязан называться по slug-идентификатору
/// (`i0001.rs`), а slug — первый аргумент. Статус обязателен (решение 45).
///
/// Необязательные поля, когда они есть, пишутся после обязательных секцией
/// `; поле: значение`; запись без секции собирается с умолчаниями (ADR-2026-076).
#[macro_export]
macro_rules! invariant {
    ($id:literal, $($field:ident : $value:expr),* $(,)? $(; $($opt:ident : $optv:expr),* $(,)?)?) => {
        /// Запись инварианта этого файла.
        pub static INVARIANT: $crate::Invariant = $crate::Invariant {
            id: $id,
            $($field: $value,)*
            optional: $crate::__optional_section!($crate::InvariantOptional; $($($opt: $optv),*)?),
        }
        .checked();
    };
}

/// Регистрация независимого чтения работы. Файл обязан называться по
/// slug-идентификатору (`v0001.rs`), а slug — первый аргумент. Угол `angle`,
/// находки `findings` (решение 46), работа `work`, проверяющий `reviewer`
/// (решение 66) и прочитанный коммит `reviewed` (ADR-2026-066) обязательны.
///
/// Необязательные поля, когда они есть, пишутся после обязательных секцией
/// `; поле: значение`; запись без секции собирается с умолчаниями (ADR-2026-076).
#[macro_export]
macro_rules! review {
    ($id:literal, $($field:ident : $value:expr),* $(,)? $(; $($opt:ident : $optv:expr),* $(,)?)?) => {
        /// Запись чтения этого файла.
        pub static REVIEW: $crate::Review = $crate::Review {
            id: $id,
            $($field: $value,)*
            optional: $crate::__optional_section!($crate::ReviewOptional; $($($opt: $optv),*)?),
        };
    };
}

/// Регистрация гарантии (решение 41): обещание, атака и контроль. Файл
/// обязан называться по slug-идентификатору (`g-*.rs`), а slug — первый
/// аргумент. Атака и контроль — ссылки на разметку: запись без существующих
/// тестов не компилируется, а равные атака и контроль отвергает вычисление
/// константы (E0080). Поля идут в порядке `promise`, `attack`, `control`.
/// Секции необязательных полей после `;` у `guarantee!` нет: порядок полей
/// закреплён (ADR-2026-076).
#[macro_export]
macro_rules! guarantee {
    ($id:literal, promise: $promise:expr, attack: $attack:expr, control: $control:expr $(,)?) => {
        /// Запись гарантии этого файла.
        pub static GUARANTEE: $crate::Guarantee =
            $crate::Guarantee::new($id, $promise, $attack, $control);
    };
}
