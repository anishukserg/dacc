//! Атаки на форму записей ограничений, обновлений, уровней, допусков,
//! компонентов и сторонних зависимостей (ADR-2026-076). Обязательное поле пропущено — отказ E0063 с
//! именем поля; неизвестное поле в литерале — отказ E0560, а в секции после `;` — отказ
//! E0609, оба с именем поля. Контроль рядом: полная запись собирается и без секции, и
//! с ней. Код ошибки доказывает отказ по этой причине, а имя поля в сообщении —
//! свойство компилятора, doctest его не читает.
//!
//! ## limitation!
//!
//! Контроль:
//!
//! ```
//! { dacc_work::limitation!("l-x", title: dacc_core::NonEmptyStr::new("l"), violated: dacc_core::NonEmptyStr::new("v")); }
//! { dacc_work::limitation!("l-x", title: dacc_core::NonEmptyStr::new("l"), violated: dacc_core::NonEmptyStr::new("v");); }
//! ```
//!
//! Пропущенное обязательное поле `violated`:
//!
//! ```compile_fail,E0063
//! dacc_work::limitation!("l-x", title: dacc_core::NonEmptyStr::new("l"));
//! ```
//!
//! Неизвестное поле в литерале:
//!
//! ```compile_fail,E0560
//! dacc_work::limitation!("l-x", title: dacc_core::NonEmptyStr::new("l"), violated: dacc_core::NonEmptyStr::new("v"), no_such_field: 1);
//! ```
//!
//! Неизвестное поле в секции необязательных:
//!
//! ```compile_fail,E0609
//! dacc_work::limitation!("l-x", title: dacc_core::NonEmptyStr::new("l"), violated: dacc_core::NonEmptyStr::new("v"); no_such_field: 1);
//! ```
//!
//! ## upgrade!
//!
//! Контроль:
//!
//! ```
//! { dacc_work::upgrade!("u-x", from: dacc_core::NonEmptyStr::new("1.0.0"), to: dacc_core::NonEmptyStr::new("1.1.0"), subject: dacc_core::NonEmptyStr::new("s"), how: dacc_core::NonEmptyStr::new("h")); }
//! { dacc_work::upgrade!("u-x", from: dacc_core::NonEmptyStr::new("1.0.0"), to: dacc_core::NonEmptyStr::new("1.1.0"), subject: dacc_core::NonEmptyStr::new("s"), how: dacc_core::NonEmptyStr::new("h");); }
//! ```
//!
//! Пропущенное обязательное поле `how`:
//!
//! ```compile_fail,E0063
//! dacc_work::upgrade!("u-x", from: dacc_core::NonEmptyStr::new("1.0.0"), to: dacc_core::NonEmptyStr::new("1.1.0"), subject: dacc_core::NonEmptyStr::new("s"));
//! ```
//!
//! Неизвестное поле в литерале:
//!
//! ```compile_fail,E0560
//! dacc_work::upgrade!("u-x", from: dacc_core::NonEmptyStr::new("1.0.0"), to: dacc_core::NonEmptyStr::new("1.1.0"), subject: dacc_core::NonEmptyStr::new("s"), how: dacc_core::NonEmptyStr::new("h"), no_such_field: 1);
//! ```
//!
//! Неизвестное поле в секции необязательных:
//!
//! ```compile_fail,E0609
//! dacc_work::upgrade!("u-x", from: dacc_core::NonEmptyStr::new("1.0.0"), to: dacc_core::NonEmptyStr::new("1.1.0"), subject: dacc_core::NonEmptyStr::new("s"), how: dacc_core::NonEmptyStr::new("h"); no_such_field: 1);
//! ```
//!
//! ## level!
//!
//! Контроль:
//!
//! ```
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! { dacc_work::level!("level-x", subsystem: dacc_core::taxon!(Subsystem, Core), level: dacc_work::Level::L2); }
//! { dacc_work::level!("level-x", subsystem: dacc_core::taxon!(Subsystem, Core), level: dacc_work::Level::L2;); }
//! ```
//!
//! Пропущенное обязательное поле `level`:
//!
//! ```compile_fail,E0063
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! dacc_work::level!("level-x", subsystem: dacc_core::taxon!(Subsystem, Core));
//! ```
//!
//! Неизвестное поле в литерале:
//!
//! ```compile_fail,E0560
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! dacc_work::level!("level-x", subsystem: dacc_core::taxon!(Subsystem, Core), level: dacc_work::Level::L2, no_such_field: 1);
//! ```
//!
//! Неизвестное поле в секции необязательных:
//!
//! ```compile_fail,E0609
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! dacc_work::level!("level-x", subsystem: dacc_core::taxon!(Subsystem, Core), level: dacc_work::Level::L2; no_such_field: 1);
//! ```
//!
//! ## admission!
//!
//! Контроль:
//!
//! ```
//! { dacc_work::admission!("a-x", identity: dacc_work::Identity::Human { name: dacc_core::NonEmptyStr::new("h") }, rights: dacc_work::Rights { authorship: true, landing: false, irreversible: false, loosen: false }); }
//! { dacc_work::admission!("a-x", identity: dacc_work::Identity::Human { name: dacc_core::NonEmptyStr::new("h") }, rights: dacc_work::Rights { authorship: true, landing: false, irreversible: false, loosen: false };); }
//! ```
//!
//! Пропущенное обязательное поле `rights`:
//!
//! ```compile_fail,E0063
//! dacc_work::admission!("a-x", identity: dacc_work::Identity::Human { name: dacc_core::NonEmptyStr::new("h") });
//! ```
//!
//! Неизвестное поле в литерале:
//!
//! ```compile_fail,E0560
//! dacc_work::admission!("a-x", identity: dacc_work::Identity::Human { name: dacc_core::NonEmptyStr::new("h") }, rights: dacc_work::Rights { authorship: true, landing: false, irreversible: false, loosen: false }, no_such_field: 1);
//! ```
//!
//! Неизвестное поле в секции необязательных:
//!
//! ```compile_fail,E0609
//! dacc_work::admission!("a-x", identity: dacc_work::Identity::Human { name: dacc_core::NonEmptyStr::new("h") }, rights: dacc_work::Rights { authorship: true, landing: false, irreversible: false, loosen: false }; no_such_field: 1);
//! ```
//!
//! ## component!
//!
//! Контроль:
//!
//! ```
//! dacc_core::declare_taxonomy! { Subsystem => [Core], Team => [Core] }
//! { dacc_work::component!("c-x", member: dacc_core::MemberRef::__from_scan("dacc-core"), subsystem: dacc_core::taxon!(Subsystem, Core), owner: dacc_core::taxon!(Team, Core), rules: dacc_work::RulesEntry::Macro); }
//! { dacc_work::component!("c-x", member: dacc_core::MemberRef::__from_scan("dacc-core"), subsystem: dacc_core::taxon!(Subsystem, Core), owner: dacc_core::taxon!(Team, Core), rules: dacc_work::RulesEntry::Macro;); }
//! ```
//!
//! Пропущенное обязательное поле `rules`:
//!
//! ```compile_fail,E0063
//! dacc_core::declare_taxonomy! { Subsystem => [Core], Team => [Core] }
//! dacc_work::component!("c-x", member: dacc_core::MemberRef::__from_scan("dacc-core"), subsystem: dacc_core::taxon!(Subsystem, Core), owner: dacc_core::taxon!(Team, Core));
//! ```
//!
//! Неизвестное поле в литерале:
//!
//! ```compile_fail,E0560
//! dacc_core::declare_taxonomy! { Subsystem => [Core], Team => [Core] }
//! dacc_work::component!("c-x", member: dacc_core::MemberRef::__from_scan("dacc-core"), subsystem: dacc_core::taxon!(Subsystem, Core), owner: dacc_core::taxon!(Team, Core), rules: dacc_work::RulesEntry::Macro, no_such_field: 1);
//! ```
//!
//! Неизвестное поле в секции необязательных:
//!
//! ```compile_fail,E0609
//! dacc_core::declare_taxonomy! { Subsystem => [Core], Team => [Core] }
//! dacc_work::component!("c-x", member: dacc_core::MemberRef::__from_scan("dacc-core"), subsystem: dacc_core::taxon!(Subsystem, Core), owner: dacc_core::taxon!(Team, Core), rules: dacc_work::RulesEntry::Macro; no_such_field: 1);
//! ```
//!
//! ## `third_party!`
//!
//! Контроль:
//!
//! ```
//! { dacc_work::third_party!("tp-x", title: dacc_core::NonEmptyStr::new("t"), package: dacc_core::NonEmptyStr::new("x"), in_product: dacc_work::Rating::Yes, attack_surface: dacc_work::Rating::No, security_function: dacc_work::Rating::Indirect, rationale: dacc_core::NonEmptyStr::new("r")); }
//! { dacc_work::third_party!("tp-x", title: dacc_core::NonEmptyStr::new("t"), package: dacc_core::NonEmptyStr::new("x"), in_product: dacc_work::Rating::Yes, attack_surface: dacc_work::Rating::No, security_function: dacc_work::Rating::Indirect, rationale: dacc_core::NonEmptyStr::new("r");); }
//! ```
//!
//! Пропущенное обязательное поле `rationale`:
//!
//! ```compile_fail,E0063
//! dacc_work::third_party!("tp-x", title: dacc_core::NonEmptyStr::new("t"), package: dacc_core::NonEmptyStr::new("x"), in_product: dacc_work::Rating::Yes, attack_surface: dacc_work::Rating::No, security_function: dacc_work::Rating::Indirect);
//! ```
//!
//! Неизвестное поле в литерале:
//!
//! ```compile_fail,E0560
//! dacc_work::third_party!("tp-x", title: dacc_core::NonEmptyStr::new("t"), package: dacc_core::NonEmptyStr::new("x"), in_product: dacc_work::Rating::Yes, attack_surface: dacc_work::Rating::No, security_function: dacc_work::Rating::Indirect, rationale: dacc_core::NonEmptyStr::new("r"), no_such_field: 1);
//! ```
//!
//! Неизвестное поле в секции необязательных:
//!
//! ```compile_fail,E0609
//! dacc_work::third_party!("tp-x", title: dacc_core::NonEmptyStr::new("t"), package: dacc_core::NonEmptyStr::new("x"), in_product: dacc_work::Rating::Yes, attack_surface: dacc_work::Rating::No, security_function: dacc_work::Rating::Indirect, rationale: dacc_core::NonEmptyStr::new("r"); no_such_field: 1);
//! ```
