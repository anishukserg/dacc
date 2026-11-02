//! Атаки на форму записей плана: направления, срезов, работ и обязательств
//! (ADR-2026-076). Обязательное поле пропущено — отказ E0063 с именем поля;
//! неизвестное поле в литерале — отказ E0560, а в секции после `;` — отказ
//! E0609, оба с именем поля. Контроль рядом: полная запись собирается и без
//! секции, и с ней. Код ошибки доказывает отказ по этой причине, а имя поля в
//! сообщении — свойство компилятора, doctest его не читает.
//!
//! ## thrust!
//!
//! Контроль:
//!
//! ```
//! { dacc_work::thrust!("t-x", title: dacc_core::NonEmptyStr::new("t"), outcome: dacc_core::NonEmptyStr::new("o")); }
//! { dacc_work::thrust!("t-x", title: dacc_core::NonEmptyStr::new("t"), outcome: dacc_core::NonEmptyStr::new("o");); }
//! ```
//!
//! Пропущенное обязательное поле `outcome`:
//!
//! ```compile_fail,E0063
//! dacc_work::thrust!("t-x", title: dacc_core::NonEmptyStr::new("t"));
//! ```
//!
//! Неизвестное поле в литерале:
//!
//! ```compile_fail,E0560
//! dacc_work::thrust!("t-x", title: dacc_core::NonEmptyStr::new("t"), outcome: dacc_core::NonEmptyStr::new("o"), no_such_field: 1);
//! ```
//!
//! Неизвестное поле в секции необязательных:
//!
//! ```compile_fail,E0609
//! dacc_work::thrust!("t-x", title: dacc_core::NonEmptyStr::new("t"), outcome: dacc_core::NonEmptyStr::new("o"); no_such_field: 1);
//! ```
//!
//! ## slice!
//!
//! Контроль:
//!
//! ```
//! { dacc_work::slice!("s-x", title: dacc_core::NonEmptyStr::new("s"), thrust: dacc_core::ThrustRef::__from_scan("t-x"), outcome: dacc_core::NonEmptyStr::new("o"), specification: dacc_core::RfcRef::__from_scan("rfc-x"), max_radius: dacc_core::BlastRadius::Crate); }
//! { dacc_work::slice!("s-x", title: dacc_core::NonEmptyStr::new("s"), thrust: dacc_core::ThrustRef::__from_scan("t-x"), outcome: dacc_core::NonEmptyStr::new("o"), specification: dacc_core::RfcRef::__from_scan("rfc-x"), max_radius: dacc_core::BlastRadius::Crate;); }
//! ```
//!
//! Пропущенное обязательное поле `max_radius`:
//!
//! ```compile_fail,E0063
//! dacc_work::slice!("s-x", title: dacc_core::NonEmptyStr::new("s"), thrust: dacc_core::ThrustRef::__from_scan("t-x"), outcome: dacc_core::NonEmptyStr::new("o"), specification: dacc_core::RfcRef::__from_scan("rfc-x"));
//! ```
//!
//! Неизвестное поле в литерале:
//!
//! ```compile_fail,E0560
//! dacc_work::slice!("s-x", title: dacc_core::NonEmptyStr::new("s"), thrust: dacc_core::ThrustRef::__from_scan("t-x"), outcome: dacc_core::NonEmptyStr::new("o"), specification: dacc_core::RfcRef::__from_scan("rfc-x"), max_radius: dacc_core::BlastRadius::Crate, no_such_field: 1);
//! ```
//!
//! Неизвестное поле в секции необязательных:
//!
//! ```compile_fail,E0609
//! dacc_work::slice!("s-x", title: dacc_core::NonEmptyStr::new("s"), thrust: dacc_core::ThrustRef::__from_scan("t-x"), outcome: dacc_core::NonEmptyStr::new("o"), specification: dacc_core::RfcRef::__from_scan("rfc-x"), max_radius: dacc_core::BlastRadius::Crate; no_such_field: 1);
//! ```
//!
//! ## work!
//!
//! Контроль:
//!
//! ```
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! { dacc_work::work!("w-x", title: dacc_core::NonEmptyStr::new("w"), slice: dacc_core::SliceRef::__from_scan("s-x"), origin: dacc_work::WorkOrigin::Toil { justification: dacc_core::NonEmptyStr::new("j") }, taxon: dacc_core::taxon!(Subsystem, Core), radius: dacc_core::BlastRadius::Local, outcome: dacc_core::NonEmptyStr::new("o")); }
//! { dacc_work::work!("w-x", title: dacc_core::NonEmptyStr::new("w"), slice: dacc_core::SliceRef::__from_scan("s-x"), origin: dacc_work::WorkOrigin::Toil { justification: dacc_core::NonEmptyStr::new("j") }, taxon: dacc_core::taxon!(Subsystem, Core), radius: dacc_core::BlastRadius::Local, outcome: dacc_core::NonEmptyStr::new("o");); }
//! ```
//!
//! Пропущенное обязательное поле `outcome`:
//!
//! ```compile_fail,E0063
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! dacc_work::work!("w-x", title: dacc_core::NonEmptyStr::new("w"), slice: dacc_core::SliceRef::__from_scan("s-x"), origin: dacc_work::WorkOrigin::Toil { justification: dacc_core::NonEmptyStr::new("j") }, taxon: dacc_core::taxon!(Subsystem, Core), radius: dacc_core::BlastRadius::Local);
//! ```
//!
//! Неизвестное поле в литерале:
//!
//! ```compile_fail,E0560
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! dacc_work::work!("w-x", title: dacc_core::NonEmptyStr::new("w"), slice: dacc_core::SliceRef::__from_scan("s-x"), origin: dacc_work::WorkOrigin::Toil { justification: dacc_core::NonEmptyStr::new("j") }, taxon: dacc_core::taxon!(Subsystem, Core), radius: dacc_core::BlastRadius::Local, outcome: dacc_core::NonEmptyStr::new("o"), no_such_field: 1);
//! ```
//!
//! Неизвестное поле в секции необязательных:
//!
//! ```compile_fail,E0609
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! dacc_work::work!("w-x", title: dacc_core::NonEmptyStr::new("w"), slice: dacc_core::SliceRef::__from_scan("s-x"), origin: dacc_work::WorkOrigin::Toil { justification: dacc_core::NonEmptyStr::new("j") }, taxon: dacc_core::taxon!(Subsystem, Core), radius: dacc_core::BlastRadius::Local, outcome: dacc_core::NonEmptyStr::new("o"); no_such_field: 1);
//! ```
//!
//! ## obligation!
//!
//! Контроль:
//!
//! ```
//! { dacc_work::obligation!("o-x", title: dacc_core::NonEmptyStr::new("o"), discharge: dacc_work::Discharge::ByObligation, criteria: dacc_core::nonempty_str!["мера"]); }
//! { dacc_work::obligation!("o-x", title: dacc_core::NonEmptyStr::new("o"), discharge: dacc_work::Discharge::ByObligation, criteria: dacc_core::nonempty_str!["мера"];); }
//! ```
//!
//! Пропущенное обязательное поле `criteria`:
//!
//! ```compile_fail,E0063
//! dacc_work::obligation!("o-x", title: dacc_core::NonEmptyStr::new("o"), discharge: dacc_work::Discharge::ByObligation);
//! ```
//!
//! Неизвестное поле в литерале:
//!
//! ```compile_fail,E0560
//! dacc_work::obligation!("o-x", title: dacc_core::NonEmptyStr::new("o"), discharge: dacc_work::Discharge::ByObligation, criteria: dacc_core::nonempty_str!["мера"], no_such_field: 1);
//! ```
//!
//! Неизвестное поле в секции необязательных:
//!
//! ```compile_fail,E0609
//! dacc_work::obligation!("o-x", title: dacc_core::NonEmptyStr::new("o"), discharge: dacc_work::Discharge::ByObligation, criteria: dacc_core::nonempty_str!["мера"]; no_such_field: 1);
//! ```
