//! Атаки на гарантии схемы слоя работы. Каждая — `compile_fail`-тест
//! с кодом ошибки и позитивным контролем той же формы.
//!
//! ## Исследование, объявляющее приземление кода
//!
//! ```compile_fail,E0559
//! use dacc_core::nonempty_str;
//! fn attack() -> dacc_work::WorkOrigin {
//!     dacc_work::WorkOrigin::Inquiry {
//!         question: *nonempty_str!["Нужен ли CI?"].first(),
//!         produces: dacc_work::InquiryOutcome::Adr,
//!         timebox_days: std::num::NonZeroU16::new(5).unwrap(),
//!         lands_code: true,
//!     }
//! }
//! ```
//!
//! Контроль:
//!
//! ```
//! use dacc_core::nonempty_str;
//! fn control() -> dacc_work::WorkOrigin {
//!     dacc_work::WorkOrigin::Inquiry {
//!         question: *nonempty_str!["Нужен ли CI?"].first(),
//!         produces: dacc_work::InquiryOutcome::Adr,
//!         timebox_days: std::num::NonZeroU16::new(5).unwrap(),
//!     }
//! }
//! assert!(!control().lands_code());
//! ```
//!
//! ## Исследование без срока
//!
//! Срок — `NonZeroU16`, и литерал `0` не собирается в поле схемы:
//!
//! ```compile_fail,E0308
//! use dacc_core::nonempty_str;
//! fn attack() -> dacc_work::WorkOrigin {
//!     dacc_work::WorkOrigin::Inquiry {
//!         question: *nonempty_str!["Нужен ли CI?"].first(),
//!         produces: dacc_work::InquiryOutcome::Adr,
//!         timebox_days: 0,
//!     }
//! }
//! ```
//!
//! Контроль: то же исследование с ненулевым сроком собирается и не приземляет
//! код.
//!
//! ```
//! use dacc_core::nonempty_str;
//! fn control() -> dacc_work::WorkOrigin {
//!     dacc_work::WorkOrigin::Inquiry {
//!         question: *nonempty_str!["Нужен ли CI?"].first(),
//!         produces: dacc_work::InquiryOutcome::Adr,
//!         timebox_days: std::num::NonZeroU16::new(1).unwrap(),
//!     }
//! }
//! assert!(!control().lands_code());
//! ```
//!
//! ## Радиус работы выше потолка её среза
//!
//! ```compile_fail,E0080
//! use dacc_core::{BlastRadius, NonEmptyStr, RfcRef, SliceRef, ThrustRef};
//! use dacc_work::{Slice, WorkItem, WorkOrigin};
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! static SLICE: Slice = Slice {
//!     id: "s-001", title: NonEmptyStr::new("срез"), thrust: ThrustRef::__from_scan("t-001"),
//!     outcome: NonEmptyStr::new("исход"), specification: RfcRef::__from_scan("rfc-2026-001"),
//!     max_radius: BlastRadius::Crate,
//!     optional: dacc_work::SliceOptional::NONE,
//! };
//! static WORK: WorkItem = WorkItem {
//!     id: "w-001", title: NonEmptyStr::new("работа"), slice: SliceRef::__from_scan("s-001"),
//!     origin: WorkOrigin::Toil { justification: NonEmptyStr::new("рутина") },
//!     taxon: Subsystem::Core, radius: BlastRadius::Persistent,
//!     outcome: NonEmptyStr::new("готово"),
//!     optional: dacc_work::WorkItemOptional::NONE,
//! };
//! const _: () = assert!(dacc_work::radius_within_slice(&WORK, &[&SLICE]));
//! ```
//!
//! Контроль — тот же срез, радиус в пределах потолка:
//!
//! ```
//! use dacc_core::{BlastRadius, NonEmptyStr, RfcRef, SliceRef, ThrustRef};
//! use dacc_work::{Slice, WorkItem, WorkOrigin};
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! static SLICE: Slice = Slice {
//!     id: "s-001", title: NonEmptyStr::new("срез"), thrust: ThrustRef::__from_scan("t-001"),
//!     outcome: NonEmptyStr::new("исход"), specification: RfcRef::__from_scan("rfc-2026-001"),
//!     max_radius: BlastRadius::Crate,
//!     optional: dacc_work::SliceOptional::NONE,
//! };
//! static WORK: WorkItem = WorkItem {
//!     id: "w-001", title: NonEmptyStr::new("работа"), slice: SliceRef::__from_scan("s-001"),
//!     origin: WorkOrigin::Toil { justification: NonEmptyStr::new("рутина") },
//!     taxon: Subsystem::Core, radius: BlastRadius::Local,
//!     outcome: NonEmptyStr::new("готово"),
//!     optional: dacc_work::WorkItemOptional::NONE,
//! };
//! const _: () = assert!(dacc_work::radius_within_slice(&WORK, &[&SLICE]));
//! ```
//!
//! ## Уборка по ссылке на живое решение
//!
//! ```compile_fail,E0308
//! fn attack(live: dacc_core::AdrRef) -> dacc_work::WorkOrigin {
//!     dacc_work::WorkOrigin::Retirement(live)
//! }
//! ```
//!
//! Контроль:
//!
//! ```
//! fn control(retired: dacc_core::SupersededRef) -> dacc_work::WorkOrigin {
//!     dacc_work::WorkOrigin::Retirement(retired)
//! }
//! ```
//!
//! ## Рутина объявляет радиус выше Local
//!
//! ```compile_fail,E0080
//! use dacc_core::{BlastRadius, NonEmptyStr, RfcRef, SliceRef, ThrustRef};
//! use dacc_work::{Slice, WorkItem, WorkOrigin};
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! static SLICE: Slice = Slice {
//!     id: "s-001", title: NonEmptyStr::new("срез"), thrust: ThrustRef::__from_scan("t-001"),
//!     outcome: NonEmptyStr::new("исход"), specification: RfcRef::__from_scan("rfc-2026-001"),
//!     max_radius: BlastRadius::Crate,
//!     optional: dacc_work::SliceOptional::NONE,
//! };
//! static WORK: WorkItem = WorkItem {
//!     id: "w-001", title: NonEmptyStr::new("работа"), slice: SliceRef::__from_scan("s-001"),
//!     origin: WorkOrigin::Toil { justification: NonEmptyStr::new("рутина") },
//!     taxon: Subsystem::Core, radius: BlastRadius::Crate,
//!     outcome: NonEmptyStr::new("готово"),
//!     optional: dacc_work::WorkItemOptional::NONE,
//! };
//! const _: () = assert!(dacc_work::toil_within_local_radius(&WORK));
//! ```
//!
//! Контроль — тот же заготовок, радиус Local:
//!
//! ```
//! use dacc_core::{BlastRadius, NonEmptyStr, RfcRef, SliceRef, ThrustRef};
//! use dacc_work::{Slice, WorkItem, WorkOrigin};
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! static SLICE: Slice = Slice {
//!     id: "s-001", title: NonEmptyStr::new("срез"), thrust: ThrustRef::__from_scan("t-001"),
//!     outcome: NonEmptyStr::new("исход"), specification: RfcRef::__from_scan("rfc-2026-001"),
//!     max_radius: BlastRadius::Crate,
//!     optional: dacc_work::SliceOptional::NONE,
//! };
//! static WORK: WorkItem = WorkItem {
//!     id: "w-001", title: NonEmptyStr::new("работа"), slice: SliceRef::__from_scan("s-001"),
//!     origin: WorkOrigin::Toil { justification: NonEmptyStr::new("рутина") },
//!     taxon: Subsystem::Core, radius: BlastRadius::Local,
//!     outcome: NonEmptyStr::new("готово"),
//!     optional: dacc_work::WorkItemOptional::NONE,
//! };
//! const _: () = assert!(dacc_work::toil_within_local_radius(&WORK));
//! ```
//!
//! ## Рутина выше Local, которая ещё не посажена
//!
//! Норма о радиусе Toil появилась позже, чем были посажены работы, и прошлого она не меняет
//! (дефект, работа w-toil-landed-radius): судит её сверка с состоянием работы, и нарушает норму
//! только работа, у которой события ещё впереди — запланированная или начатая. Скан порождает
//! это утверждение вместо прежнего, а ошибка вычисления константы остаётся ошибкой вычисления.
//!
//! Начатая работа Toil с радиусом Crate:
//!
//! ```compile_fail,E0080
//! use dacc_core::{BlastRadius, NonEmptyStr, SliceRef, WorkRef};
//! use dacc_work::{WorkItem, WorkItemOptional, WorkOrigin, WorkState};
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! static WORK: WorkItem = WorkItem {
//!     id: "w-001", title: NonEmptyStr::new("работа"), slice: SliceRef::__from_scan("s-001"),
//!     origin: WorkOrigin::Toil { justification: NonEmptyStr::new("рутина") },
//!     taxon: Subsystem::Core, radius: BlastRadius::Crate,
//!     outcome: NonEmptyStr::new("готово"),
//!     optional: WorkItemOptional::NONE,
//! };
//! const STATES: &[(WorkRef, WorkState)] = &[(WorkRef::__from_scan("w-001"), WorkState::Started)];
//! const _: () = assert!(dacc_work::toil_radius_settled(&WORK, STATES));
//! ```
//!
//! Запланированная — та же запись, событий в журнале нет:
//!
//! ```compile_fail,E0080
//! use dacc_core::{BlastRadius, NonEmptyStr, SliceRef, WorkRef};
//! use dacc_work::{WorkItem, WorkItemOptional, WorkOrigin, WorkState};
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! static WORK: WorkItem = WorkItem {
//!     id: "w-001", title: NonEmptyStr::new("работа"), slice: SliceRef::__from_scan("s-001"),
//!     origin: WorkOrigin::Toil { justification: NonEmptyStr::new("рутина") },
//!     taxon: Subsystem::Core, radius: BlastRadius::Crate,
//!     outcome: NonEmptyStr::new("готово"),
//!     optional: WorkItemOptional::NONE,
//! };
//! const STATES: &[(WorkRef, WorkState)] = &[(WorkRef::__from_scan("w-001"), WorkState::Planned)];
//! const _: () = assert!(dacc_work::toil_radius_settled(&WORK, STATES));
//! ```
//!
//! Контроль — те же записи: посаженная, посаженная из истории и снятая работа Toil с радиусом
//! Crate собираются, как и работа Toil с радиусом Local в любом состоянии:
//!
//! ```
//! use dacc_core::{BlastRadius, NonEmptyStr, SliceRef, WorkRef};
//! use dacc_work::{WorkItem, WorkItemOptional, WorkOrigin, WorkState};
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! static ABOVE: WorkItem = WorkItem {
//!     id: "w-001", title: NonEmptyStr::new("работа"), slice: SliceRef::__from_scan("s-001"),
//!     origin: WorkOrigin::Toil { justification: NonEmptyStr::new("рутина") },
//!     taxon: Subsystem::Core, radius: BlastRadius::Crate,
//!     outcome: NonEmptyStr::new("готово"),
//!     optional: WorkItemOptional::NONE,
//! };
//! static LOCAL: WorkItem = WorkItem {
//!     id: "w-002", title: NonEmptyStr::new("работа"), slice: SliceRef::__from_scan("s-001"),
//!     origin: WorkOrigin::Toil { justification: NonEmptyStr::new("рутина") },
//!     taxon: Subsystem::Core, radius: BlastRadius::Local,
//!     outcome: NonEmptyStr::new("готово"),
//!     optional: WorkItemOptional::NONE,
//! };
//! const LANDED: &[(WorkRef, WorkState)] = &[(WorkRef::__from_scan("w-001"), WorkState::Landed)];
//! const HISTORY: &[(WorkRef, WorkState)] =
//!     &[(WorkRef::__from_scan("w-001"), WorkState::LandedFromHistory)];
//! const ABANDONED: &[(WorkRef, WorkState)] =
//!     &[(WorkRef::__from_scan("w-001"), WorkState::Abandoned)];
//! const PLANNED: &[(WorkRef, WorkState)] = &[(WorkRef::__from_scan("w-002"), WorkState::Planned)];
//! const STARTED: &[(WorkRef, WorkState)] = &[(WorkRef::__from_scan("w-002"), WorkState::Started)];
//! const _: () = assert!(dacc_work::toil_radius_settled(&ABOVE, LANDED));
//! const _: () = assert!(dacc_work::toil_radius_settled(&ABOVE, HISTORY));
//! const _: () = assert!(dacc_work::toil_radius_settled(&ABOVE, ABANDONED));
//! const _: () = assert!(dacc_work::toil_radius_settled(&LOCAL, PLANNED));
//! const _: () = assert!(dacc_work::toil_radius_settled(&LOCAL, STARTED));
//! ```
//!
//! ## Обязательство без критериев решения
//!
//! ```compile_fail,E0063
//! use dacc_core::NonEmptyStr;
//! use dacc_work::{Discharge, Obligation};
//! static OBLIGATION: Obligation = Obligation {
//!     id: "o-fix-x",
//!     title: NonEmptyStr::new("Перейти на …"),
//!     discharge: Discharge::ByObligation,
//!     optional: dacc_work::ObligationOptional::NONE,
//! };
//! ```
//!
//! Контроль — те же поля и критерий решения:
//!
//! ```
//! use dacc_core::{nonempty_str, NonEmptyStr};
//! use dacc_work::{Discharge, Obligation};
//! static OBLIGATION: Obligation = Obligation {
//!     id: "o-fix-x",
//!     title: NonEmptyStr::new("Перейти на …"),
//!     discharge: Discharge::ByObligation,
//!     criteria: nonempty_str!["названа мера решения"],
//!     optional: dacc_work::ObligationOptional::NONE,
//! };
//! ```
//!
//! ## Закрытый долг продукта как погашение записи известного долга
//!
//! Запись известного долга, погашаемая закрытым долгом продукта, не
//! собирается (решение 62): свёртка таблицы статусов — вычисление константы.
//!
//! ```compile_fail,E0080
//! use dacc_core::{AdrRef, DebtRef, DebtStatus};
//! use dacc_rules::Measure;
//! use dacc_work::{DebtDischarge, Known, Rule};
//! const DEBT: DebtRef = DebtRef::__from_scan("TD-1");
//! static RULE: Rule = Rule {
//!     id: "r-x", origin: AdrRef::__from_scan("adr-2026-040"), measure: Measure::NoModRs,
//!     known: &[Known { path: "src/a.rs", measure: 600, discharge: DebtDischarge::ByDebt(DEBT) }],
//!     inventory: &[], members: &[], scope: &[], tests: &[],
//! };
//! const STATUS: &[(DebtRef, DebtStatus)] = &[(DEBT, DebtStatus::Closed)];
//! const _: () = assert!(dacc_work::rule_discharges_live(&RULE, &[], STATUS));
//! ```
//!
//! Контроль — тот же долг открыт:
//!
//! ```
//! use dacc_core::{AdrRef, DebtRef, DebtStatus};
//! use dacc_rules::Measure;
//! use dacc_work::{DebtDischarge, Known, Rule};
//! const DEBT: DebtRef = DebtRef::__from_scan("TD-1");
//! static RULE: Rule = Rule {
//!     id: "r-x", origin: AdrRef::__from_scan("adr-2026-040"), measure: Measure::NoModRs,
//!     known: &[Known { path: "src/a.rs", measure: 600, discharge: DebtDischarge::ByDebt(DEBT) }],
//!     inventory: &[], members: &[], scope: &[], tests: &[],
//! };
//! const STATUS: &[(DebtRef, DebtStatus)] = &[(DEBT, DebtStatus::Open)];
//! const _: () = assert!(dacc_work::rule_discharges_live(&RULE, &[], STATUS));
//! ```
//!
//! ## Погашение строкой или ссылкой не того вида
//!
//! Строковое погашение решения 55 исчезло, а работа не подходит на место долга
//! продукта:
//!
//! ```compile_fail,E0308
//! fn attack(work: dacc_core::WorkRef) -> dacc_work::DebtDischarge {
//!     dacc_work::DebtDischarge::ByDebt(work)
//! }
//! ```
//!
//! ```compile_fail,E0308
//! fn attack() -> dacc_work::DebtDischarge {
//!     dacc_work::DebtDischarge::ByWork("w-split-gate")
//! }
//! ```
//!
//! Контроль — ссылка своего вида в каждом из двух способов:
//!
//! ```
//! fn control(work: dacc_core::WorkRef, debt: dacc_core::DebtRef) -> [dacc_work::DebtDischarge; 2] {
//!     [dacc_work::DebtDischarge::ByWork(work), dacc_work::DebtDischarge::ByDebt(debt)]
//! }
//! ```
//!
//! ## Дефект без названного нарушенного обещания
//!
//! Defect не требует записи `limitation!`, но нарушенное обещание обязано быть
//! названо прямо в работе (решение 63): пустое `violated` — ошибка вычисления
//! константы, а не находка валидатора.
//!
//! ```compile_fail,E0080
//! use dacc_core::{NonEmptyStr, RfcRef};
//! use dacc_work::WorkOrigin;
//! static ORIGIN: WorkOrigin = WorkOrigin::Defect {
//!     specification: RfcRef::__from_scan("rfc-2026-001"),
//!     violated: NonEmptyStr::new(""),
//! };
//! ```
//!
//! Контроль — то же происхождение с названным обещанием собирается и
//! приземляет код:
//!
//! ```
//! use dacc_core::{NonEmptyStr, RfcRef};
//! use dacc_work::WorkOrigin;
//! static ORIGIN: WorkOrigin = WorkOrigin::Defect {
//!     specification: RfcRef::__from_scan("rfc-2026-001"),
//!     violated: NonEmptyStr::new("значение должно быть положительным"),
//! };
//! assert!(ORIGIN.lands_code());
//! ```
//!
//! ## Принятое ограничение, которое объявляет и живая работа Divergence
//!
//! Ограничение со статусом Accepted не требует работы Divergence (ADR-2026-078), и не снятая
//! работа, которая на него всё же ссылается, — второе состояние той же записи: состояние одно,
//! и сверка — ошибка вычисления константы, а не находка валидатора.
//!
//! ```compile_fail,E0080
//! use dacc_core::{BlastRadius, LimitationRef, NonEmptyStr, RfcRef, SliceRef, WorkRef};
//! use dacc_work::{Limitation, LimitationOptional, LimitationStatus, WorkItem, WorkItemOptional, WorkOrigin, WorkState};
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! static LIMITATION: Limitation = Limitation {
//!     id: "l-x", title: NonEmptyStr::new("ограничение"), violated: NonEmptyStr::new("расхождение"),
//!     optional: LimitationOptional { status: LimitationStatus::Accepted(NonEmptyStr::new("принято: не чиним")) },
//! };
//! static WORK: WorkItem = WorkItem {
//!     id: "w-001", title: NonEmptyStr::new("работа"), slice: SliceRef::__from_scan("s-001"),
//!     origin: WorkOrigin::Divergence {
//!         specification: RfcRef::__from_scan("rfc-2026-001"),
//!         limitation: LimitationRef::__from_scan("l-x"),
//!     },
//!     taxon: Subsystem::Core, radius: BlastRadius::Local,
//!     outcome: NonEmptyStr::new("готово"),
//!     optional: WorkItemOptional::NONE,
//! };
//! const STATES: &[(WorkRef, WorkState)] = &[(WorkRef::__from_scan("w-001"), WorkState::Started)];
//! const _: () = assert!(dacc_work::accepted_limitation_unclaimed(&LIMITATION, &[&WORK], STATES));
//! ```
//!
//! Контроль — та же запись, но работа снята: снятая работа принятию не мешает. Живое и снятое
//! ограничение с работой Divergence собирается, как прежде, и принятое без работы тоже:
//!
//! ```
//! use dacc_core::{BlastRadius, LimitationRef, NonEmptyStr, RfcRef, SliceRef, WorkRef};
//! use dacc_work::{Limitation, LimitationOptional, LimitationStatus, WorkItem, WorkItemOptional, WorkOrigin, WorkState};
//! dacc_core::declare_taxonomy! { Subsystem => [Core] }
//! static ACCEPTED: Limitation = Limitation {
//!     id: "l-x", title: NonEmptyStr::new("ограничение"), violated: NonEmptyStr::new("расхождение"),
//!     optional: LimitationOptional { status: LimitationStatus::Accepted(NonEmptyStr::new("принято: не чиним")) },
//! };
//! static RESOLVED: Limitation = Limitation {
//!     id: "l-z", title: NonEmptyStr::new("ограничение"), violated: NonEmptyStr::new("расхождение"),
//!     optional: LimitationOptional { status: LimitationStatus::Resolved(WorkRef::__from_scan("w-002")) },
//! };
//! static PLAIN: Limitation = Limitation {
//!     id: "l-y", title: NonEmptyStr::new("ограничение"), violated: NonEmptyStr::new("расхождение"),
//!     optional: LimitationOptional::NONE,
//! };
//! static WORK_OF_X: WorkItem = WorkItem {
//!     id: "w-001", title: NonEmptyStr::new("работа"), slice: SliceRef::__from_scan("s-001"),
//!     origin: WorkOrigin::Divergence {
//!         specification: RfcRef::__from_scan("rfc-2026-001"),
//!         limitation: LimitationRef::__from_scan("l-x"),
//!     },
//!     taxon: Subsystem::Core, radius: BlastRadius::Local,
//!     outcome: NonEmptyStr::new("готово"),
//!     optional: WorkItemOptional::NONE,
//! };
//! static WORK_OF_Y: WorkItem = WorkItem {
//!     id: "w-002", title: NonEmptyStr::new("работа"), slice: SliceRef::__from_scan("s-001"),
//!     origin: WorkOrigin::Divergence {
//!         specification: RfcRef::__from_scan("rfc-2026-001"),
//!         limitation: LimitationRef::__from_scan("l-y"),
//!     },
//!     taxon: Subsystem::Core, radius: BlastRadius::Local,
//!     outcome: NonEmptyStr::new("готово"),
//!     optional: WorkItemOptional::NONE,
//! };
//! const STATES: &[(WorkRef, WorkState)] = &[
//!     (WorkRef::__from_scan("w-001"), WorkState::Abandoned),
//!     (WorkRef::__from_scan("w-002"), WorkState::Planned),
//! ];
//! const WORK: &[&WorkItem] = &[&WORK_OF_X, &WORK_OF_Y];
//! const _: () = assert!(dacc_work::accepted_limitation_unclaimed(&ACCEPTED, WORK, STATES));
//! const _: () = assert!(dacc_work::accepted_limitation_unclaimed(&PLAIN, WORK, STATES));
//! const _: () = assert!(dacc_work::accepted_limitation_unclaimed(&ACCEPTED, &[], STATES));
//! const _: () = assert!(dacc_work::limitations_declared(&[&ACCEPTED, &RESOLVED], &[]));
//! ```
