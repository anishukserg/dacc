//! Атаки на форму записей слоя знания (ADR-2026-076): решения, спецификации,
//! инварианта и чтения. Обязательное поле пропущено — отказ E0063 с именем
//! поля; неизвестное поле в литерале — отказ E0560, а в секции после `;` — отказ E0609, оба
//! с именем поля. Контроль рядом: полная запись собирается и без секции, и с ней.
//! Код ошибки доказывает отказ по этой причине, а имя поля в сообщении —
//! свойство компилятора, doctest его не читает.
//!
//! ## adr!
//!
//! Контроль:
//!
//! ```
//! dacc_core::declare_channels! { Public }
//! { dacc_knowledge::adr!(title: "т", status: dacc_knowledge::DocStatus::Active, subsystems: &[], channel: channel::Public, context: "к", decision: "р", trade_offs: &[], constraints: &[], authors: dacc_core::nonempty_str!["а"], decided_at: dacc_core::date!(2026, 11, 2), breaking: dacc_knowledge::Breaking::No, introduces_norm: false, code_refs: &[], related_rfcs: &[]); }
//! { dacc_knowledge::adr!(title: "т", status: dacc_knowledge::DocStatus::Active, subsystems: &[], channel: channel::Public, context: "к", decision: "р", trade_offs: &[], constraints: &[], authors: dacc_core::nonempty_str!["а"], decided_at: dacc_core::date!(2026, 11, 2), breaking: dacc_knowledge::Breaking::No, introduces_norm: false, code_refs: &[], related_rfcs: &[];); }
//! ```
//!
//! Пропущенное обязательное поле `related_rfcs`:
//!
//! ```compile_fail,E0063
//! dacc_core::declare_channels! { Public }
//! dacc_knowledge::adr!(title: "т", status: dacc_knowledge::DocStatus::Active, subsystems: &[], channel: channel::Public, context: "к", decision: "р", trade_offs: &[], constraints: &[], authors: dacc_core::nonempty_str!["а"], decided_at: dacc_core::date!(2026, 11, 2), breaking: dacc_knowledge::Breaking::No, introduces_norm: false, code_refs: &[]);
//! ```
//!
//! Неизвестное поле в литерале:
//!
//! ```compile_fail,E0560
//! dacc_core::declare_channels! { Public }
//! dacc_knowledge::adr!(title: "т", status: dacc_knowledge::DocStatus::Active, subsystems: &[], channel: channel::Public, context: "к", decision: "р", trade_offs: &[], constraints: &[], authors: dacc_core::nonempty_str!["а"], decided_at: dacc_core::date!(2026, 11, 2), breaking: dacc_knowledge::Breaking::No, introduces_norm: false, code_refs: &[], related_rfcs: &[], no_such_field: 1);
//! ```
//!
//! Неизвестное поле в секции необязательных:
//!
//! ```compile_fail,E0609
//! dacc_core::declare_channels! { Public }
//! dacc_knowledge::adr!(title: "т", status: dacc_knowledge::DocStatus::Active, subsystems: &[], channel: channel::Public, context: "к", decision: "р", trade_offs: &[], constraints: &[], authors: dacc_core::nonempty_str!["а"], decided_at: dacc_core::date!(2026, 11, 2), breaking: dacc_knowledge::Breaking::No, introduces_norm: false, code_refs: &[], related_rfcs: &[]; no_such_field: 1);
//! ```
//!
//! ## rfc!
//!
//! Контроль:
//!
//! ```
//! dacc_core::declare_channels! { Public }
//! { dacc_knowledge::rfc!(title: "т", status: dacc_knowledge::DocStatus::Active, target: &[], channel: channel::Public, goal: "ц", input_contract: "в", output_contract: "и", invariants: dacc_core::nonempty_str!["д"], authors: dacc_core::nonempty_str!["а"], decided_at: dacc_core::date!(2026, 11, 2), decided_by: &[], introduces_norm: false); }
//! { dacc_knowledge::rfc!(title: "т", status: dacc_knowledge::DocStatus::Active, target: &[], channel: channel::Public, goal: "ц", input_contract: "в", output_contract: "и", invariants: dacc_core::nonempty_str!["д"], authors: dacc_core::nonempty_str!["а"], decided_at: dacc_core::date!(2026, 11, 2), decided_by: &[], introduces_norm: false;); }
//! ```
//!
//! Пропущенное обязательное поле `introduces_norm`:
//!
//! ```compile_fail,E0063
//! dacc_core::declare_channels! { Public }
//! dacc_knowledge::rfc!(title: "т", status: dacc_knowledge::DocStatus::Active, target: &[], channel: channel::Public, goal: "ц", input_contract: "в", output_contract: "и", invariants: dacc_core::nonempty_str!["д"], authors: dacc_core::nonempty_str!["а"], decided_at: dacc_core::date!(2026, 11, 2), decided_by: &[]);
//! ```
//!
//! Неизвестное поле в литерале:
//!
//! ```compile_fail,E0560
//! dacc_core::declare_channels! { Public }
//! dacc_knowledge::rfc!(title: "т", status: dacc_knowledge::DocStatus::Active, target: &[], channel: channel::Public, goal: "ц", input_contract: "в", output_contract: "и", invariants: dacc_core::nonempty_str!["д"], authors: dacc_core::nonempty_str!["а"], decided_at: dacc_core::date!(2026, 11, 2), decided_by: &[], introduces_norm: false, no_such_field: 1);
//! ```
//!
//! Неизвестное поле в секции необязательных:
//!
//! ```compile_fail,E0609
//! dacc_core::declare_channels! { Public }
//! dacc_knowledge::rfc!(title: "т", status: dacc_knowledge::DocStatus::Active, target: &[], channel: channel::Public, goal: "ц", input_contract: "в", output_contract: "и", invariants: dacc_core::nonempty_str!["д"], authors: dacc_core::nonempty_str!["а"], decided_at: dacc_core::date!(2026, 11, 2), decided_by: &[], introduces_norm: false; no_such_field: 1);
//! ```
//!
//! ## invariant!
//!
//! Контроль:
//!
//! ```
//! { dacc_knowledge::invariant!("i-x", specification: dacc_core::RfcRef::__from_scan("rfc-x"), status: dacc_knowledge::InvariantStatus::Planned, statement: dacc_core::NonEmptyStr::new("с"), rationale: "р", enforced_by: &[], tests: &[]); }
//! { dacc_knowledge::invariant!("i-x", specification: dacc_core::RfcRef::__from_scan("rfc-x"), status: dacc_knowledge::InvariantStatus::Planned, statement: dacc_core::NonEmptyStr::new("с"), rationale: "р", enforced_by: &[], tests: &[];); }
//! ```
//!
//! Пропущенное обязательное поле `tests`:
//!
//! ```compile_fail,E0063
//! dacc_knowledge::invariant!("i-x", specification: dacc_core::RfcRef::__from_scan("rfc-x"), status: dacc_knowledge::InvariantStatus::Planned, statement: dacc_core::NonEmptyStr::new("с"), rationale: "р", enforced_by: &[]);
//! ```
//!
//! Неизвестное поле в литерале:
//!
//! ```compile_fail,E0560
//! dacc_knowledge::invariant!("i-x", specification: dacc_core::RfcRef::__from_scan("rfc-x"), status: dacc_knowledge::InvariantStatus::Planned, statement: dacc_core::NonEmptyStr::new("с"), rationale: "р", enforced_by: &[], tests: &[], no_such_field: 1);
//! ```
//!
//! Неизвестное поле в секции необязательных:
//!
//! ```compile_fail,E0609
//! dacc_knowledge::invariant!("i-x", specification: dacc_core::RfcRef::__from_scan("rfc-x"), status: dacc_knowledge::InvariantStatus::Planned, statement: dacc_core::NonEmptyStr::new("с"), rationale: "р", enforced_by: &[], tests: &[]; no_such_field: 1);
//! ```
//!
//! ## review!
//!
//! Контроль:
//!
//! ```
//! { dacc_knowledge::review!("v-x", title: dacc_core::NonEmptyStr::new("т"), angle: dacc_core::NonEmptyStr::new("у"), work: dacc_core::WorkRef::__from_scan("w-x"), reviewer: dacc_knowledge::Reviewer::Outside { name: dacc_core::NonEmptyStr::new("п") }, reviewed: dacc_knowledge::Reviewed::Unbound, findings: &[], authors: dacc_core::nonempty_str!["ч"], decided_at: dacc_core::date!(2026, 11, 2)); }
//! { dacc_knowledge::review!("v-x", title: dacc_core::NonEmptyStr::new("т"), angle: dacc_core::NonEmptyStr::new("у"), work: dacc_core::WorkRef::__from_scan("w-x"), reviewer: dacc_knowledge::Reviewer::Outside { name: dacc_core::NonEmptyStr::new("п") }, reviewed: dacc_knowledge::Reviewed::Unbound, findings: &[], authors: dacc_core::nonempty_str!["ч"], decided_at: dacc_core::date!(2026, 11, 2);); }
//! ```
//!
//! Пропущенное обязательное поле `decided_at`:
//!
//! ```compile_fail,E0063
//! dacc_knowledge::review!("v-x", title: dacc_core::NonEmptyStr::new("т"), angle: dacc_core::NonEmptyStr::new("у"), work: dacc_core::WorkRef::__from_scan("w-x"), reviewer: dacc_knowledge::Reviewer::Outside { name: dacc_core::NonEmptyStr::new("п") }, reviewed: dacc_knowledge::Reviewed::Unbound, findings: &[], authors: dacc_core::nonempty_str!["ч"]);
//! ```
//!
//! Неизвестное поле в литерале:
//!
//! ```compile_fail,E0560
//! dacc_knowledge::review!("v-x", title: dacc_core::NonEmptyStr::new("т"), angle: dacc_core::NonEmptyStr::new("у"), work: dacc_core::WorkRef::__from_scan("w-x"), reviewer: dacc_knowledge::Reviewer::Outside { name: dacc_core::NonEmptyStr::new("п") }, reviewed: dacc_knowledge::Reviewed::Unbound, findings: &[], authors: dacc_core::nonempty_str!["ч"], decided_at: dacc_core::date!(2026, 11, 2), no_such_field: 1);
//! ```
//!
//! Неизвестное поле в секции необязательных:
//!
//! ```compile_fail,E0609
//! dacc_knowledge::review!("v-x", title: dacc_core::NonEmptyStr::new("т"), angle: dacc_core::NonEmptyStr::new("у"), work: dacc_core::WorkRef::__from_scan("w-x"), reviewer: dacc_knowledge::Reviewer::Outside { name: dacc_core::NonEmptyStr::new("п") }, reviewed: dacc_knowledge::Reviewed::Unbound, findings: &[], authors: dacc_core::nonempty_str!["ч"], decided_at: dacc_core::date!(2026, 11, 2); no_such_field: 1);
//! ```
