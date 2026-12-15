//! The work layer: goals, slices, work items.
//!
//! The minimal slice for self-testing: only the fields without which the "work
//! has an origin" invariant breaks. Records have no status field — the state of
//! a work item is the fold of the journal: `WorkState` is generated when the
//! registry is built from the events.
//!
//! What is deliberately absent: `severity`, `service_class`, `size`,
//! `depends_on`, `touches`, gate references. They will appear together with the
//! mechanisms that consume them — a gate catalog, a stream, task boundaries. A
//! field without a consumer is a tax on creating work with no payoff.

// Нестабильные возможности запрещены и в doctest: lints манифеста на них не
// распространяются, а атаки выполняются под RUSTC_BOOTSTRAP (решение 12).
#![doc(test(attr(forbid(unstable_features))))]
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 37 мест на 2026-12-15"
)]
#![expect(clippy::as_conversions, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![cfg_attr(
    test,
    expect(clippy::assert_is_empty, reason = "LINT-DEBT: 11 мест на 2026-12-15")
)]
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 18 мест на 2026-12-15")]
#![expect(clippy::excessive_nesting, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::indexing_slicing, reason = "LINT-DEBT: 58 мест на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 6 мест на 2026-12-15"
)]
#![expect(
    clippy::must_use_candidate,
    reason = "LINT-DEBT: 26 мест на 2026-12-15"
)]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![cfg_attr(
    test,
    expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")
)]
#![expect(
    clippy::wildcard_enum_match_arm,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    missing_debug_implementations,
    reason = "LINT-DEBT: 7 мест на 2026-12-15"
)]
#![expect(missing_docs, reason = "LINT-DEBT: 65 мест на 2026-12-15")]
#![cfg_attr(
    test,
    expect(redundant_imports, reason = "LINT-DEBT: 5 мест на 2026-12-15")
)]
#![cfg_attr(
    test,
    expect(unreachable_pub, reason = "LINT-DEBT: 22 места на 2026-12-15")
)]
#![cfg_attr(
    test,
    expect(unused_qualifications, reason = "LINT-DEBT: 1 место на 2026-12-15")
)]

// Правила о форме дерева проверяются при сборке крейта (решение 60, работа w-file-size-rule).
dacc_rules_macro::check_crate!();

pub mod attacks;
mod component;
mod consistency;
mod graph;
pub mod graph_attacks;
pub mod graph_build_attacks;
pub mod guarantee_attacks;
mod intake;
pub mod intake_attacks;
pub mod intake_outcome_attacks;
mod optional;
pub mod plan_record_attacks;
mod refusal;
pub mod registry_record_attacks;
pub mod roadmap;
mod rule;
mod schema;

pub use component::{Component, RulesEntry};
pub use consistency::{
    accepted_limitation_unclaimed, limitation_lifecycle, limitations_declared, norms_reconciled,
    obligations_redeemed, radius_within_slice, toil_radius_settled, toil_within_local_radius,
    LimitationLifecycle,
};
#[doc(hidden)]
pub use dacc_core::__optional_section;
pub use dacc_core::date::CalendarDate;
pub use graph::{
    build_allowance_needed, build_script_allowed, edge_not_banned, graph_is_acyclic,
    lints_inherited_or_known, lints_known_still_needed, DepKind, Lints,
};
pub use intake::{
    due_not_before_opened, intakes_reconciled, Intake, IntakeKind, IntakeOutcome, KnowledgeRef,
};
#[doc(hidden)]
pub use refusal::{__refusal, Refusal};
pub use rule::{debt_is_open, rule_discharges_live, DebtDischarge, Known, Rule};

pub use optional::{
    AdmissionProfileOptional, ComponentOptional, ConformanceOptional, LimitationOptional,
    LimitationStatus, ObligationOptional, SliceOptional, ThrustOptional, UpgradeAction,
    UpgradeOptional, WorkItemOptional,
};
pub use schema::{
    AdmissionProfile, Conformance, Discharge, Identity, InquiryOutcome, Level, Limitation,
    Obligation, Rights, Slice, Thrust, Upgrade, WorkItem, WorkOrigin, WorkState,
};

/// Регистрация направления. Файл обязан называться по slug-идентификатору
/// (`t-pilot.rs`), а slug — первый аргумент.
///
/// Необязательные поля, когда они есть, пишутся после обязательных секцией
/// `; поле: значение`; запись без секции собирается с умолчаниями (ADR-2026-076).
#[macro_export]
macro_rules! thrust {
    ($id:literal, $($field:ident : $value:expr),* $(,)? $(; $($opt:ident : $optv:expr),* $(,)?)?) => {
        /// Запись направления этого файла.
        pub static THRUST: $crate::Thrust = $crate::Thrust {
            id: $id,
            $($field: $value,)*
            optional: $crate::__optional_section!($crate::ThrustOptional; $($($opt: $optv),*)?),
        };
    };
}

/// Регистрация среза. Файл обязан называться по slug-идентификатору
/// (`s-versioning.rs`), а slug — первый аргумент.
///
/// Необязательные поля, когда они есть, пишутся после обязательных секцией
/// `; поле: значение`; запись без секции собирается с умолчаниями (ADR-2026-076).
#[macro_export]
macro_rules! slice {
    ($id:literal, $($field:ident : $value:expr),* $(,)? $(; $($opt:ident : $optv:expr),* $(,)?)?) => {
        /// Запись среза этого файла.
        pub static SLICE: $crate::Slice = $crate::Slice {
            id: $id,
            $($field: $value,)*
            optional: $crate::__optional_section!($crate::SliceOptional; $($($opt: $optv),*)?),
        };
    };
}

/// Регистрация единицы работы. Файл обязан называться по slug-идентификатору
/// (`w-fix-gitignore.rs`), а slug — первый аргумент.
///
/// Необязательные поля, когда они есть, пишутся после обязательных секцией
/// `; поле: значение`; запись без секции собирается с умолчаниями (ADR-2026-076).
#[macro_export]
macro_rules! work {
    ($id:literal, $($field:ident : $value:expr),* $(,)? $(; $($opt:ident : $optv:expr),* $(,)?)?) => {
        /// Запись единицы работы этого файла.
        pub static WORK: $crate::WorkItem = $crate::WorkItem {
            id: $id,
            $($field: $value,)*
            optional: $crate::__optional_section!($crate::WorkItemOptional; $($($opt: $optv),*)?),
        };
    };
}

/// Регистрация обязательства. Файл обязан называться по slug-идентификатору
/// (`o-fix-x.rs`), а slug — первый аргумент. Условие погашения `discharge` —
/// типизированный предикат [`Discharge`] — и критерии решения `criteria`
/// обязательны (решение 35): вопрос не погашается «когда-нибудь» без
/// названной меры.
///
/// Необязательные поля, когда они есть, пишутся после обязательных секцией
/// `; поле: значение`; запись без секции собирается с умолчаниями (ADR-2026-076).
#[macro_export]
macro_rules! obligation {
    ($id:literal, $($field:ident : $value:expr),* $(,)? $(; $($opt:ident : $optv:expr),* $(,)?)?) => {
        /// Запись обязательства этого файла.
        pub static OBLIGATION: $crate::Obligation = $crate::Obligation {
            id: $id,
            $($field: $value,)*
            optional: $crate::__optional_section!($crate::ObligationOptional; $($($opt: $optv),*)?),
        };
    };
}

/// Регистрация ограничения. Файл обязан называться по slug-идентификатору
/// (`l-fix-x.rs`), а slug — первый аргумент. Утверждение о расхождении
/// `violated` обязательно: необъявленное расхождение не выразимо.
///
/// Необязательные поля, когда они есть, пишутся после обязательных секцией
/// `; поле: значение`; запись без секции собирается с умолчаниями (ADR-2026-076).
#[macro_export]
macro_rules! limitation {
    ($id:literal, $($field:ident : $value:expr),* $(,)? $(; $($opt:ident : $optv:expr),* $(,)?)?) => {
        /// Запись ограничения этого файла.
        pub static LIMITATION: $crate::Limitation = $crate::Limitation {
            id: $id,
            $($field: $value,)*
            optional: $crate::__optional_section!($crate::LimitationOptional; $($($opt: $optv),*)?),
        };
    };
}

/// Регистрация инструкции повышения версии. Файл обязан называться по
/// slug-идентификатору (`u-0-4-0-scan-journal.rs`), а slug — первый аргумент.
/// Поля `from`, `to`, `subject` и `how` обязательны (решение 44).
///
/// Необязательные поля, когда они есть, пишутся после обязательных секцией
/// `; поле: значение`; запись без секции собирается с умолчаниями (ADR-2026-076).
#[macro_export]
macro_rules! upgrade {
    ($id:literal, $($field:ident : $value:expr),* $(,)? $(; $($opt:ident : $optv:expr),* $(,)?)?) => {
        /// Запись инструкции повышения версии этого файла.
        pub static UPGRADE: $crate::Upgrade = $crate::Upgrade {
            id: $id,
            $($field: $value,)*
            optional: $crate::__optional_section!($crate::UpgradeOptional; $($($opt: $optv),*)?),
        };
    };
}

/// Регистрация объявления уровня внедрения подсистемы. Файл обязан называться
/// по slug-идентификатору (`level-cli.rs`), а slug — первый аргумент. Поля
/// `subsystem` и `level` обязательны.
///
/// Необязательные поля, когда они есть, пишутся после обязательных секцией
/// `; поле: значение`; запись без секции собирается с умолчаниями (ADR-2026-076).
#[macro_export]
macro_rules! level {
    ($id:literal, $($field:ident : $value:expr),* $(,)? $(; $($opt:ident : $optv:expr),* $(,)?)?) => {
        /// Запись объявления уровня этого файла.
        pub static LEVEL: $crate::Conformance = $crate::Conformance {
            id: $id,
            $($field: $value,)*
            optional: $crate::__optional_section!($crate::ConformanceOptional; $($($opt: $optv),*)?),
        };
    };
}

/// Регистрация профиля допуска исполнителя (срез s-executor-admission). Файл
/// обязан называться по slug-идентификатору (`a-*.rs`), а slug — первый
/// аргумент. Поля `identity` и `rights` обязательны.
///
/// Необязательные поля, когда они есть, пишутся после обязательных секцией
/// `; поле: значение`; запись без секции собирается с умолчаниями (ADR-2026-076).
#[macro_export]
macro_rules! admission {
    ($id:literal, $($field:ident : $value:expr),* $(,)? $(; $($opt:ident : $optv:expr),* $(,)?)?) => {
        /// Запись профиля допуска этого файла.
        pub static ADMISSION: $crate::AdmissionProfile = $crate::AdmissionProfile {
            id: $id,
            $($field: $value,)*
            optional: $crate::__optional_section!($crate::AdmissionProfileOptional; $($($opt: $optv),*)?),
        };
    };
}

/// Регистрация правила о форме дерева (срез s-rules-entry). Файл обязан
/// называться по slug-идентификатору (`r-file-size.rs`), а slug — первый
/// аргумент. Поля `origin`, `measure` и `known` обязательны.
///
/// Поля `inventory` (закрепления правила `PatternInventory`), `members` (члены,
/// в которых правило действует: шаблоны имён пакетов, `*`, `?`, `!` исключает),
/// `scope` (область у мер без собственной
/// области) и `tests` (тестовые пути правила вдобавок к встроенным)
/// необязательны: запись без них собирается как прежде, с пустыми
/// закреплениями, во всех членах, по всем файлам и с одной встроенной
/// классификацией тестов. С любым из них поля пишутся строго в порядке
/// `origin`, `measure`, `known`, `inventory`, `members`, `scope`, `tests`,
/// необязательные можно опустить; скан отказывает при другом порядке
/// раньше компилятора. Запись без необязательных полей может писать
/// обязательные в любом порядке.
#[macro_export]
macro_rules! rule {
    ($id:literal,
     origin: $origin:expr,
     measure: $measure:expr,
     known: $known:expr
     $(, inventory: $inventory:expr)?
     $(, members: $members:expr)?
     $(, scope: $scope:expr)?
     $(, tests: $tests:expr)?
     $(,)?) => {
        /// Запись правила этого файла.
        pub static RULE: $crate::Rule = $crate::Rule {
            id: $id,
            origin: $origin,
            measure: $measure,
            known: $known,
            inventory: $crate::__rule_or!([$($inventory)?] &[]),
            members: $crate::__rule_or!([$($members)?] &[]),
            scope: $crate::__rule_or!([$($scope)?] &[]),
            tests: $crate::__rule_or!([$($tests)?] &[]),
        };
    };
    ($id:literal, $($field:ident : $value:expr),* $(,)?) => {
        /// Запись правила этого файла.
        pub static RULE: $crate::Rule = $crate::Rule {
            id: $id,
            $($field: $value,)*
            inventory: &[],
            members: &[],
            scope: &[],
            tests: &[],
        };
    };
}

/// Значение необязательного поля записи `rule!`: заданное, а без него — умолчание. Деталь
/// реализации макроса `rule!`.
#[doc(hidden)]
#[macro_export]
macro_rules! __rule_or {
    ([$value:expr] $default:expr) => {
        $value
    };
    ([] $default:expr) => {
        $default
    };
}
