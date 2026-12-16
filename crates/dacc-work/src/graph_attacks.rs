//! Атаки на суждение `LintsInherited` о члене снимка (работа w-rule-lints-inherited, решение 68).
//! Скан реестра порождает на каждого члена `const _: () = assert!(…)` над этими функциями; здесь
//! та же форма утверждения. Каждая атака — `compile_fail,E0080` и позитивный контроль той же
//! формы: контроль без атаки не доказывает, что проверка жива, а атака без контроля — что она
//! падает по своей причине.
//!
//! ## Член со своими линтами и без записи долга
//!
//! ```compile_fail,E0080
//! use dacc_core::AdrRef;
//! use dacc_work::Lints;
//! dacc_work::rule!("r-lints",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::LintsInherited, known: &[],
//! );
//! const _: () = assert!(dacc_work::lints_inherited_or_known(&RULE, "crates/a/Cargo.toml", Lints::Own));
//! ```
//!
//! Контроль — тот же член, манифест которого записан долгом на единицу:
//!
//! ```
//! use dacc_core::{AdrRef, WorkRef};
//! use dacc_work::{DebtDischarge, Known, Lints};
//! dacc_work::rule!("r-lints",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::LintsInherited,
//!     known: &[Known {
//!         path: "crates/a/Cargo.toml", measure: 1,
//!         discharge: DebtDischarge::ByWork(WorkRef::__from_scan("w-lints")),
//!     }],
//! );
//! const _: () = assert!(dacc_work::lints_inherited_or_known(&RULE, "crates/a/Cargo.toml", Lints::Own));
//! ```
//!
//! ## Член без таблицы линтов и запись долга на другого члена
//!
//! Запись долга называет манифест, и чужой манифест этого члена не оправдывает:
//!
//! ```compile_fail,E0080
//! use dacc_core::{AdrRef, WorkRef};
//! use dacc_work::{DebtDischarge, Known, Lints};
//! dacc_work::rule!("r-lints",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::LintsInherited,
//!     known: &[Known {
//!         path: "crates/b/Cargo.toml", measure: 1,
//!         discharge: DebtDischarge::ByWork(WorkRef::__from_scan("w-lints")),
//!     }],
//! );
//! const _: () = assert!(dacc_work::lints_inherited_or_known(&RULE, "crates/a/Cargo.toml", Lints::Absent));
//! ```
//!
//! Контроль — член, наследующий линты рабочего пространства, записи не требует:
//!
//! ```
//! use dacc_core::AdrRef;
//! use dacc_work::Lints;
//! dacc_work::rule!("r-lints",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::LintsInherited, known: &[],
//! );
//! const _: () = assert!(dacc_work::lints_inherited_or_known(&RULE, "crates/a/Cargo.toml", Lints::Workspace));
//! ```
//!
//! ## Запись долга не на единицу
//!
//! Мера члена — 0 или 1; запись на два долгом члена не считается:
//!
//! ```compile_fail,E0080
//! use dacc_core::{AdrRef, WorkRef};
//! use dacc_work::{DebtDischarge, Known, Lints};
//! dacc_work::rule!("r-lints",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::LintsInherited,
//!     known: &[Known {
//!         path: "crates/a/Cargo.toml", measure: 2,
//!         discharge: DebtDischarge::ByWork(WorkRef::__from_scan("w-lints")),
//!     }],
//! );
//! const _: () = assert!(dacc_work::lints_inherited_or_known(&RULE, "crates/a/Cargo.toml", Lints::Own));
//! ```
//!
//! Контроль — запись на единицу (первый контроль выше): число решает, а не наличие записи.
//!
//! ## Устаревшая запись: член уже наследует линты
//!
//! Храповик двусторонний: погашенный долг остаётся ошибкой, пока запись не снята.
//!
//! ```compile_fail,E0080
//! use dacc_core::{AdrRef, WorkRef};
//! use dacc_work::{DebtDischarge, Known, Lints};
//! dacc_work::rule!("r-lints",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::LintsInherited,
//!     known: &[Known {
//!         path: "crates/a/Cargo.toml", measure: 1,
//!         discharge: DebtDischarge::ByWork(WorkRef::__from_scan("w-lints")),
//!     }],
//! );
//! const _: () = assert!(dacc_work::lints_known_still_needed(&RULE, "crates/a/Cargo.toml", Lints::Workspace));
//! ```
//!
//! Контроль — запись на члена, у которого линты всё ещё свои:
//!
//! ```
//! use dacc_core::{AdrRef, WorkRef};
//! use dacc_work::{DebtDischarge, Known, Lints};
//! dacc_work::rule!("r-lints",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::LintsInherited,
//!     known: &[Known {
//!         path: "crates/a/Cargo.toml", measure: 1,
//!         discharge: DebtDischarge::ByWork(WorkRef::__from_scan("w-lints")),
//!     }],
//! );
//! const _: () = assert!(dacc_work::lints_known_still_needed(&RULE, "crates/a/Cargo.toml", Lints::Own));
//! ```
//!
//! ## Правило с другой мерой
//!
//! Суждение закрыто: правило не `LintsInherited` не оправдывает ни одного члена, даже наследующего
//! линты, — утверждение, порождённое для чужой записи, не проходит молча.
//!
//! ```compile_fail,E0080
//! use dacc_core::AdrRef;
//! use dacc_work::Lints;
//! dacc_work::rule!("r-no-mod-rs",
//!     origin: AdrRef::__from_scan("adr-2026-040"),
//!     measure: dacc_rules::Measure::NoModRs, known: &[],
//! );
//! const _: () = assert!(dacc_work::lints_inherited_or_known(&RULE, "crates/a/Cargo.toml", Lints::Workspace));
//! ```
//!
//! Контроль — то же правило с мерой `LintsInherited` (первый контроль выше).
//!
//! # `BannedEdges`
//!
//! Скан порождает на каждое ребро снимка между `from` и `to` правила утверждение над
//! `dacc_work::edge_not_banned`; вид ребра — его факт, а запрещены ли ребро и вид, решает запись
//! правила.
//!
//! ## Запрещённое ребро без перечня видов
//!
//! Пустой перечень запрещает ребро любого вида, и вид `build` — не исключение:
//!
//! ```compile_fail,E0080
//! use dacc_core::AdrRef;
//! use dacc_work::DepKind;
//! dacc_work::rule!("r-edge",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::BannedEdges {
//!         from: "dacc-core", to: "dacc-cli", kinds: &[], reason: "the core stays below the tool",
//!     },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::edge_not_banned(&RULE, "dacc-core", "dacc-cli", DepKind::Build));
//! ```
//!
//! Контроль — то же ребро в обратном направлении: запрещено ребро, а не пара членов:
//!
//! ```
//! use dacc_core::AdrRef;
//! use dacc_work::DepKind;
//! dacc_work::rule!("r-edge",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::BannedEdges {
//!         from: "dacc-core", to: "dacc-cli", kinds: &[], reason: "the core stays below the tool",
//!     },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::edge_not_banned(&RULE, "dacc-cli", "dacc-core", DepKind::Build));
//! ```
//!
//! ## Запрещённый вид из перечня
//!
//! ```compile_fail,E0080
//! use dacc_core::AdrRef;
//! use dacc_work::DepKind;
//! dacc_work::rule!("r-edge",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::BannedEdges {
//!         from: "dacc-core", to: "dacc-cli", kinds: &["dev"], reason: "tests must not reach the tool",
//!     },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::edge_not_banned(&RULE, "dacc-core", "dacc-cli", DepKind::Dev));
//! ```
//!
//! Контроль — тот же перечень и то же ребро другого вида: обычная зависимость не запрещена:
//!
//! ```
//! use dacc_core::AdrRef;
//! use dacc_work::DepKind;
//! dacc_work::rule!("r-edge",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::BannedEdges {
//!         from: "dacc-core", to: "dacc-cli", kinds: &["dev"], reason: "tests must not reach the tool",
//!     },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::edge_not_banned(&RULE, "dacc-core", "dacc-cli", DepKind::Normal));
//! ```
//!
//! ## Вид — не первый в перечне
//!
//! Просматривается весь перечень, а не его начало:
//!
//! ```compile_fail,E0080
//! use dacc_core::AdrRef;
//! use dacc_work::DepKind;
//! dacc_work::rule!("r-edge",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::BannedEdges {
//!         from: "dacc-core", to: "dacc-cli", kinds: &["build", "dev"], reason: "no tool in the core",
//!     },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::edge_not_banned(&RULE, "dacc-core", "dacc-cli", DepKind::Dev));
//! ```
//!
//! Контроль — вид, которого в перечне нет:
//!
//! ```
//! use dacc_core::AdrRef;
//! use dacc_work::DepKind;
//! dacc_work::rule!("r-edge",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::BannedEdges {
//!         from: "dacc-core", to: "dacc-cli", kinds: &["build", "dev"], reason: "no tool in the core",
//!     },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::edge_not_banned(&RULE, "dacc-core", "dacc-cli", DepKind::Normal));
//! ```
//!
//! ## Правило с другой мерой
//!
//! Суждение закрыто: правило не `BannedEdges` не разрешает ни одного ребра.
//!
//! ```compile_fail,E0080
//! use dacc_core::AdrRef;
//! use dacc_work::DepKind;
//! dacc_work::rule!("r-lints",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::LintsInherited,
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::edge_not_banned(&RULE, "dacc-core", "dacc-work", DepKind::Normal));
//! ```
//!
//! Контроль — правило с мерой `BannedEdges` и ребром другой пары (первый контроль выше).
//!
//! # Acyclic
//!
//! Скан порождает одно утверждение над `dacc_work::graph_is_acyclic` с членами снимка и всеми его
//! рёбрами; какие рёбра образуют проверяемый граф, решает запись правила (`kinds`), а цикл ищет
//! компилятор.
//!
//! ## Цикл из двух членов
//!
//! ```compile_fail,E0080
//! use dacc_core::AdrRef;
//! use dacc_work::DepKind;
//! dacc_work::rule!("r-acyclic",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::Acyclic { kinds: &[] },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::graph_is_acyclic(
//!     &RULE,
//!     &["dacc-core", "dacc-cli"],
//!     &[("dacc-core", "dacc-cli", DepKind::Normal), ("dacc-cli", "dacc-core", DepKind::Normal)],
//! ));
//! ```
//!
//! Контроль — то же без обратного ребра:
//!
//! ```
//! use dacc_core::AdrRef;
//! use dacc_work::DepKind;
//! dacc_work::rule!("r-acyclic",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::Acyclic { kinds: &[] },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::graph_is_acyclic(
//!     &RULE,
//!     &["dacc-core", "dacc-cli"],
//!     &[("dacc-cli", "dacc-core", DepKind::Normal)],
//! ));
//! ```
//!
//! ## Цикл, замкнутый видом из проверки
//!
//! Пустой перечень судит и dev-рёбра: цикл, который замыкает только dev-зависимость, виден:
//!
//! ```compile_fail,E0080
//! use dacc_core::AdrRef;
//! use dacc_work::DepKind;
//! dacc_work::rule!("r-acyclic",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::Acyclic { kinds: &[] },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::graph_is_acyclic(
//!     &RULE,
//!     &["a", "b"],
//!     &[("a", "b", DepKind::Normal), ("b", "a", DepKind::Dev)],
//! ));
//! ```
//!
//! Контроль — тот же граф, но проверка названа видами `normal` и `build`: dev-ребро в ней не
//! участвует, и цикла нет (так проверяют зависимости сборки):
//!
//! ```
//! use dacc_core::AdrRef;
//! use dacc_work::DepKind;
//! dacc_work::rule!("r-acyclic",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::Acyclic { kinds: &["normal", "build"] },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::graph_is_acyclic(
//!     &RULE,
//!     &["a", "b"],
//!     &[("a", "b", DepKind::Normal), ("b", "a", DepKind::Dev)],
//! ));
//! ```
//!
//! ## Цикл вдали от первого члена
//!
//! Обход не начинается с первого члена: цикл в другой части графа виден так же:
//!
//! ```compile_fail,E0080
//! use dacc_core::AdrRef;
//! use dacc_work::DepKind;
//! dacc_work::rule!("r-acyclic",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::Acyclic { kinds: &[] },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::graph_is_acyclic(
//!     &RULE,
//!     &["a", "b", "c", "d"],
//!     &[("b", "c", DepKind::Normal), ("c", "d", DepKind::Build), ("d", "b", DepKind::Normal)],
//! ));
//! ```
//!
//! Контроль — три члена без замыкающего ребра:
//!
//! ```
//! use dacc_core::AdrRef;
//! use dacc_work::DepKind;
//! dacc_work::rule!("r-acyclic",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::Acyclic { kinds: &[] },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::graph_is_acyclic(
//!     &RULE,
//!     &["a", "b", "c", "d"],
//!     &[("b", "c", DepKind::Normal), ("c", "d", DepKind::Build)],
//! ));
//! ```
//!
//! ## Ребро к члену, которого нет в списке
//!
//! Граф, о котором известно не всё, зелёным не судят:
//!
//! ```compile_fail,E0080
//! use dacc_core::AdrRef;
//! use dacc_work::DepKind;
//! dacc_work::rule!("r-acyclic",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::Acyclic { kinds: &[] },
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::graph_is_acyclic(
//!     &RULE,
//!     &["a", "b"],
//!     &[("a", "ghost", DepKind::Normal)],
//! ));
//! ```
//!
//! Контроль — ребро между известными членами (первый контроль выше).
//!
//! ## Правило с другой мерой
//!
//! ```compile_fail,E0080
//! use dacc_core::AdrRef;
//! use dacc_work::DepKind;
//! dacc_work::rule!("r-lints",
//!     origin: AdrRef::__from_scan("adr-2026-068"),
//!     measure: dacc_rules::Measure::LintsInherited,
//!     known: &[],
//! );
//! const _: () = assert!(dacc_work::graph_is_acyclic(
//!     &RULE,
//!     &["a", "b"],
//!     &[("a", "b", DepKind::Normal)],
//! ));
//! ```
//!
//! Контроль — правило с мерой Acyclic (первый контроль выше).
