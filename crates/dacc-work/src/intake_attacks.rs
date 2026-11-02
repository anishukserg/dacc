//! Атаки инвариантов входящего потока (решение 65, работа w-intake-record):
//! каждая атака `compile_fail` с кодом ошибки вычисления константы и
//! позитивный контроль той же формы, чтобы атака не прошла вакуумно.
//!
//! ## Срок раньше даты открытия
//!
//! Срок заявки не раньше даты её открытия: иначе заявка истекла бы до рождения.
//!
//! ```compile_fail,E0080
//! use dacc_core::{date, AdmissionRef, NonEmptyStr};
//! use dacc_work::{intake, IntakeKind, IntakeOutcome};
//! intake!("i-001",
//!     title: NonEmptyStr::new("Нужен экспорт"),
//!     kind: IntakeKind::Request,
//!     source: NonEmptyStr::new("пилот nerpa"),
//!     owner: AdmissionRef::__from_scan("a-maintainer"),
//!     opened: date!(2026, 10, 15),
//!     due: date!(2026, 10, 1),
//!     outcome: IntakeOutcome::Open,
//! );
//! ```
//!
//! Контроль — срок в тот же день, что и открытие, допустим:
//!
//! ```
//! use dacc_core::{date, AdmissionRef, NonEmptyStr};
//! use dacc_work::{intake, IntakeKind, IntakeOutcome};
//! intake!("i-001",
//!     title: NonEmptyStr::new("Нужен экспорт"),
//!     kind: IntakeKind::Request,
//!     source: NonEmptyStr::new("пилот nerpa"),
//!     owner: AdmissionRef::__from_scan("a-maintainer"),
//!     opened: date!(2026, 10, 1),
//!     due: date!(2026, 10, 1),
//!     outcome: IntakeOutcome::Open,
//! );
//! assert_eq!(INTAKE.kind, IntakeKind::Request);
//! ```
//!
//! ## Предложение без текста
//!
//! У предложения текст обязателен: запись без `text: include_str!(...)` вида
//! `Proposal` не собирается. Запись с текстом собирается. Путь `include_str!`
//! разрешается от файла записи, поэтому контроль берёт файл этого же крейта.
//!
//! ```compile_fail,E0080
//! use dacc_core::{date, AdmissionRef, NonEmptyStr};
//! use dacc_work::{intake, IntakeKind, IntakeOutcome};
//! intake!("i-002",
//!     title: NonEmptyStr::new("Предложить формат"),
//!     kind: IntakeKind::Proposal,
//!     source: NonEmptyStr::new("пилот nerpa"),
//!     owner: AdmissionRef::__from_scan("a-maintainer"),
//!     opened: date!(2026, 10, 1),
//!     due: date!(2026, 10, 15),
//!     outcome: IntakeOutcome::Open,
//! );
//! ```
//!
//! Контроль:
//!
//! ```
//! use dacc_core::{date, AdmissionRef, NonEmptyStr};
//! use dacc_work::{intake, IntakeKind, IntakeOutcome};
//! intake!("i-002",
//!     title: NonEmptyStr::new("Предложить формат"),
//!     kind: IntakeKind::Proposal,
//!     source: NonEmptyStr::new("пилот nerpa"),
//!     owner: AdmissionRef::__from_scan("a-maintainer"),
//!     opened: date!(2026, 10, 1),
//!     due: date!(2026, 10, 15),
//!     outcome: IntakeOutcome::Open,
//!     text: include_str!("../Cargo.toml"),
//! );
//! assert!(INTAKE.text.is_some());
//! ```
//!
//! ## Исход «стала работой» без происхождения Request
//!
//! Заявка с исходом `BecameWork(w)` сходится с работой `w` только если
//! происхождение `w` — `Request` на эту заявку; иначе утверждение, которое
//! порождает скан, не вычисляется.
//!
//! ```compile_fail,E0080
//! # use dacc_core::{date, AdmissionRef, NonEmptyStr, IntakeRef, WorkRef};
//! # use dacc_work::{intake, intakes_reconciled, IntakeKind, IntakeOutcome, WorkItem, WorkOrigin};
//! # use dacc_core::BlastRadius;
//! # dacc_core::declare_taxonomy! { Subsystem => [Work] }
//! # intake!("i-001",
//! #     title: NonEmptyStr::new("Нужен экспорт"),
//! #     kind: IntakeKind::Request,
//! #     source: NonEmptyStr::new("пилот nerpa"),
//! #     owner: AdmissionRef::__from_scan("a-maintainer"),
//! #     opened: date!(2026, 10, 1),
//! #     due: date!(2026, 10, 15),
//! #     outcome: IntakeOutcome::BecameWork(WorkRef::__from_scan("w-001")),
//! # );
//! const ITEM: WorkItem = WorkItem { id: "w-001", title: NonEmptyStr::new("Экспорт"), slice: dacc_core::SliceRef::__from_scan("s-001"), origin: WorkOrigin::Toil { justification: NonEmptyStr::new("рутина") }, taxon: Subsystem::Work, radius: BlastRadius::Local, outcome: NonEmptyStr::new("готово"), optional: dacc_work::WorkItemOptional::NONE, };
//! const _: () = assert!(intakes_reconciled(&[&INTAKE], &[&ITEM]));
//! ```
//!
//! Контроль — та же заявка и работа с происхождением Request:
//!
//! ```
//! # use dacc_core::{date, AdmissionRef, NonEmptyStr, IntakeRef, WorkRef};
//! # use dacc_work::{intake, intakes_reconciled, IntakeKind, IntakeOutcome, WorkItem, WorkOrigin};
//! # use dacc_core::BlastRadius;
//! # dacc_core::declare_taxonomy! { Subsystem => [Work] }
//! # intake!("i-001",
//! #     title: NonEmptyStr::new("Нужен экспорт"),
//! #     kind: IntakeKind::Request,
//! #     source: NonEmptyStr::new("пилот nerpa"),
//! #     owner: AdmissionRef::__from_scan("a-maintainer"),
//! #     opened: date!(2026, 10, 1),
//! #     due: date!(2026, 10, 15),
//! #     outcome: IntakeOutcome::BecameWork(WorkRef::__from_scan("w-001")),
//! # );
//! const ITEM: WorkItem = WorkItem { id: "w-001", title: NonEmptyStr::new("Экспорт"), slice: dacc_core::SliceRef::__from_scan("s-001"), origin: WorkOrigin::Request(IntakeRef::__from_scan("i-001")), taxon: Subsystem::Work, radius: BlastRadius::Local, outcome: NonEmptyStr::new("готово"), optional: dacc_work::WorkItemOptional::NONE, };
//! const _: () = assert!(intakes_reconciled(&[&INTAKE], &[&ITEM]));
//! ```
//!
//! ## Работа Request при исходе, не сошедшемся с работой
//!
//! Работа с происхождением `Request(i)` требует, чтобы исход `i` был
//! `BecameWork` на неё или `Open` (порядок планирования: заявку и работу из неё
//! пишет один коммит). Отклонённая заявка работой не становится.
//!
//! ```compile_fail,E0080
//! # use dacc_core::{date, AdmissionRef, NonEmptyStr, IntakeRef, WorkRef};
//! # use dacc_work::{intake, intakes_reconciled, IntakeKind, IntakeOutcome, WorkItem, WorkOrigin};
//! # use dacc_core::BlastRadius;
//! # dacc_core::declare_taxonomy! { Subsystem => [Work] }
//! # intake!("i-001",
//! #     title: NonEmptyStr::new("Нужен экспорт"),
//! #     kind: IntakeKind::Request,
//! #     source: NonEmptyStr::new("пилот nerpa"),
//! #     owner: AdmissionRef::__from_scan("a-maintainer"),
//! #     opened: date!(2026, 10, 1),
//! #     due: date!(2026, 10, 15),
//! #     outcome: IntakeOutcome::Rejected { reason: NonEmptyStr::new("вне охвата") },
//! # );
//! const ITEM: WorkItem = WorkItem { id: "w-001", title: NonEmptyStr::new("Экспорт"), slice: dacc_core::SliceRef::__from_scan("s-001"), origin: WorkOrigin::Request(IntakeRef::__from_scan("i-001")), taxon: Subsystem::Work, radius: BlastRadius::Local, outcome: NonEmptyStr::new("готово"), optional: dacc_work::WorkItemOptional::NONE, };
//! const _: () = assert!(intakes_reconciled(&[&INTAKE], &[&ITEM]));
//! ```
//!
//! Контроль — заявка ещё открыта:
//!
//! ```
//! # use dacc_core::{date, AdmissionRef, NonEmptyStr, IntakeRef, WorkRef};
//! # use dacc_work::{intake, intakes_reconciled, IntakeKind, IntakeOutcome, WorkItem, WorkOrigin};
//! # use dacc_core::BlastRadius;
//! # dacc_core::declare_taxonomy! { Subsystem => [Work] }
//! # intake!("i-001",
//! #     title: NonEmptyStr::new("Нужен экспорт"),
//! #     kind: IntakeKind::Request,
//! #     source: NonEmptyStr::new("пилот nerpa"),
//! #     owner: AdmissionRef::__from_scan("a-maintainer"),
//! #     opened: date!(2026, 10, 1),
//! #     due: date!(2026, 10, 15),
//! #     outcome: IntakeOutcome::Open,
//! # );
//! const ITEM: WorkItem = WorkItem { id: "w-001", title: NonEmptyStr::new("Экспорт"), slice: dacc_core::SliceRef::__from_scan("s-001"), origin: WorkOrigin::Request(IntakeRef::__from_scan("i-001")), taxon: Subsystem::Work, radius: BlastRadius::Local, outcome: NonEmptyStr::new("готово"), optional: dacc_work::WorkItemOptional::NONE, };
//! const _: () = assert!(intakes_reconciled(&[&INTAKE], &[&ITEM]));
//! ```
//!
//! Исход «стала работой» на эту же работу тоже сходится:
//!
//! ```
//! # use dacc_core::{date, AdmissionRef, NonEmptyStr, IntakeRef, WorkRef};
//! # use dacc_work::{intake, intakes_reconciled, IntakeKind, IntakeOutcome, WorkItem, WorkOrigin};
//! # use dacc_core::BlastRadius;
//! # dacc_core::declare_taxonomy! { Subsystem => [Work] }
//! # intake!("i-001",
//! #     title: NonEmptyStr::new("Нужен экспорт"),
//! #     kind: IntakeKind::Request,
//! #     source: NonEmptyStr::new("пилот nerpa"),
//! #     owner: AdmissionRef::__from_scan("a-maintainer"),
//! #     opened: date!(2026, 10, 1),
//! #     due: date!(2026, 10, 15),
//! #     outcome: IntakeOutcome::BecameWork(WorkRef::__from_scan("w-001")),
//! # );
//! const ITEM: WorkItem = WorkItem { id: "w-001", title: NonEmptyStr::new("Экспорт"), slice: dacc_core::SliceRef::__from_scan("s-001"), origin: WorkOrigin::Request(IntakeRef::__from_scan("i-001")), taxon: Subsystem::Work, radius: BlastRadius::Local, outcome: NonEmptyStr::new("готово"), optional: dacc_work::WorkItemOptional::NONE, };
//! const _: () = assert!(intakes_reconciled(&[&INTAKE], &[&ITEM]));
//! ```
