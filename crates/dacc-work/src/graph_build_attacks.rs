//! Атаки на суждение `BuildScripts` о члене снимка (работа w-rule-build-scripts, решение 68). Скан
//! реестра порождает на каждого члена `const _: () = assert!(…)` над `build_script_allowed`, а на
//! каждого названного в перечне — над `build_allowance_needed`; здесь та же форма. Каждая атака —
//! `compile_fail,E0080` и позитивный контроль той же формы: контроль без атаки не доказывает, что
//! проверка жива, а атака без контроля — что она падает по своей причине.
//!
//! ## Build-скрипт у члена, которого нет в перечне
//!
//! ```compile_fail,E0080
//! use dacc_core::AdrRef;
//! dacc_work::rule!("r-scripts",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::BuildScripts { allowed: &["dacc-doc"] },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::build_script_allowed(&RULE, "dacc-cli", true));
//! ```
//!
//! Контроль — тот же член назван в перечне:
//!
//! ```
//! use dacc_core::AdrRef;
//! dacc_work::rule!("r-scripts",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::BuildScripts { allowed: &["dacc-doc", "dacc-cli"] },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::build_script_allowed(&RULE, "dacc-cli", true));
//! ```
//!
//! ## Имя, что лишь начинается с названного
//!
//! Сравнение точное: разрешение члену `dacc-doc` не разрешает член `dacc-doc-extra`:
//!
//! ```compile_fail,E0080
//! use dacc_core::AdrRef;
//! dacc_work::rule!("r-scripts",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::BuildScripts { allowed: &["dacc-doc"] },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::build_script_allowed(&RULE, "dacc-doc-extra", true));
//! ```
//!
//! Контроль — само названное имя (первый контроль выше): сравнение точное, а не пропускает всё.
//!
//! ## Пустой перечень
//!
//! Перечень без имён запрещает build-скрипт всем:
//!
//! ```compile_fail,E0080
//! use dacc_core::AdrRef;
//! dacc_work::rule!("r-scripts",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::BuildScripts { allowed: &[] },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::build_script_allowed(&RULE, "dacc-doc", true));
//! ```
//!
//! Контроль — тот же перечень, а у члена build-скрипта нет:
//!
//! ```
//! use dacc_core::AdrRef;
//! dacc_work::rule!("r-scripts",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::BuildScripts { allowed: &[] },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::build_script_allowed(&RULE, "dacc-doc", false));
//! ```
//!
//! ## Устаревшее разрешение
//!
//! Храповик двусторонний: член, у которого build-скрипт убрали, остаётся в перечне ошибкой, пока
//! его не вычеркнут, — иначе скрипт вернулся бы без ручки:
//!
//! ```compile_fail,E0080
//! use dacc_core::AdrRef;
//! dacc_work::rule!("r-scripts",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::BuildScripts { allowed: &["dacc-doc"] },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::build_allowance_needed(&RULE, "dacc-doc", false));
//! ```
//!
//! Контроль — у названного члена build-скрипт есть, и разрешение нужно:
//!
//! ```
//! use dacc_core::AdrRef;
//! dacc_work::rule!("r-scripts",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::BuildScripts { allowed: &["dacc-doc"] },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::build_allowance_needed(&RULE, "dacc-doc", true));
//! ```
//!
//! ## Правило с другой мерой
//!
//! Суждение закрыто: правило не `BuildScripts` не оправдывает ни одного члена, даже без build-скрипта.
//!
//! ```compile_fail,E0080
//! use dacc_core::AdrRef;
//! dacc_work::rule!("r-lints",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::LintsInherited,
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::build_script_allowed(&RULE, "dacc-doc", false));
//! ```
//!
//! Контроль — правило с мерой `BuildScripts` (первый контроль выше).
