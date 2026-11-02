//! Атаки исходов заявки `Answered` и `Noted` (решение 69, работа
//! w-intake-outcomes): каждая атака `compile_fail` с кодом ошибки и
//! позитивный контроль той же формы, чтобы атака не прошла вакуумно.
//! Порождённые сканом модули `adr`, `rfc` и `invariant` в атаках заменены
//! константами: настоящие ссылки на них — пути, и несуществующий путь не
//! собирается.
//!
//! ## «Принято к сведению» у запроса
//!
//! `Noted` — исход наблюдения: оно ничего не обещает, и «увидели, действий не
//! нужно» честно только для него. У запроса запись не собирается — ошибка
//! вычисления константы.
//!
//! ```compile_fail,E0080
//! # use dacc_core::{date, AdmissionRef, NonEmptyStr};
//! # use dacc_work::{intake, IntakeKind, IntakeOutcome};
//! intake!("i-003",
//!     title: NonEmptyStr::new("Нужен экспорт"),
//!     kind: IntakeKind::Request,
//!     source: NonEmptyStr::new("пилот nerpa"),
//!     owner: AdmissionRef::__from_scan("a-maintainer"),
//!     opened: date!(2026, 10, 1),
//!     due: date!(2026, 10, 15),
//!     outcome: IntakeOutcome::Noted { reason: NonEmptyStr::new("действий не нужно") },
//! );
//! ```
//!
//! Контроль — тот же исход у наблюдения:
//!
//! ```
//! # use dacc_core::{date, AdmissionRef, NonEmptyStr};
//! # use dacc_work::{intake, IntakeKind, IntakeOutcome};
//! intake!("i-003",
//!     title: NonEmptyStr::new("Нужен экспорт"),
//!     kind: IntakeKind::Observation,
//!     source: NonEmptyStr::new("пилот nerpa"),
//!     owner: AdmissionRef::__from_scan("a-maintainer"),
//!     opened: date!(2026, 10, 1),
//!     due: date!(2026, 10, 15),
//!     outcome: IntakeOutcome::Noted { reason: NonEmptyStr::new("действий не нужно") },
//! );
//! assert_eq!(INTAKE.kind, IntakeKind::Observation);
//! ```
//!
//! ## «Принято к сведению» у вопроса
//!
//! ```compile_fail,E0080
//! # use dacc_core::{date, AdmissionRef, NonEmptyStr};
//! # use dacc_work::{intake, IntakeKind, IntakeOutcome};
//! intake!("i-004",
//!     title: NonEmptyStr::new("Нужен ли экспорт?"),
//!     kind: IntakeKind::Question,
//!     source: NonEmptyStr::new("пилот nerpa"),
//!     owner: AdmissionRef::__from_scan("a-maintainer"),
//!     opened: date!(2026, 10, 1),
//!     due: date!(2026, 10, 15),
//!     outcome: IntakeOutcome::Noted { reason: NonEmptyStr::new("действий не нужно") },
//! );
//! ```
//!
//! ## «Принято к сведению» у предложения с текстом
//!
//! Текст у предложения есть, поэтому ошибка — от исхода, а не от недостающего
//! текста.
//!
//! ```compile_fail,E0080
//! # use dacc_core::{date, AdmissionRef, NonEmptyStr};
//! # use dacc_work::{intake, IntakeKind, IntakeOutcome};
//! intake!("i-005",
//!     title: NonEmptyStr::new("Предложить формат"),
//!     kind: IntakeKind::Proposal,
//!     source: NonEmptyStr::new("пилот nerpa"),
//!     owner: AdmissionRef::__from_scan("a-maintainer"),
//!     opened: date!(2026, 10, 1),
//!     due: date!(2026, 10, 15),
//!     outcome: IntakeOutcome::Noted { reason: NonEmptyStr::new("действий не нужно") },
//!     text: include_str!("../Cargo.toml"),
//! );
//! ```
//!
//! Контроль — то же предложение с исходом «отклонено» собирается:
//!
//! ```
//! # use dacc_core::{date, AdmissionRef, NonEmptyStr};
//! # use dacc_work::{intake, IntakeKind, IntakeOutcome};
//! intake!("i-005",
//!     title: NonEmptyStr::new("Предложить формат"),
//!     kind: IntakeKind::Proposal,
//!     source: NonEmptyStr::new("пилот nerpa"),
//!     owner: AdmissionRef::__from_scan("a-maintainer"),
//!     opened: date!(2026, 10, 1),
//!     due: date!(2026, 10, 15),
//!     outcome: IntakeOutcome::Rejected { reason: NonEmptyStr::new("вне охвата") },
//!     text: include_str!("../Cargo.toml"),
//! );
//! assert!(INTAKE.text.is_some());
//! ```
//!
//! ## Ответ несуществующим решением
//!
//! `Answered { by }` ссылается на запись знания путём к константе, которую
//! порождает скан: удалённое или опечатанное решение не резолвится.
//!
//! ```compile_fail,E0425
//! # use dacc_core::{date, AdmissionRef, AdrRef, NonEmptyStr};
//! # use dacc_work::{intake, IntakeKind, IntakeOutcome, KnowledgeRef};
//! # mod adr { use dacc_core::AdrRef; pub const adr_real: AdrRef = AdrRef::__from_scan("adr-real"); }
//! intake!("i-006",
//!     title: NonEmptyStr::new("Нужен ли экспорт?"),
//!     kind: IntakeKind::Question,
//!     source: NonEmptyStr::new("пилот nerpa"),
//!     owner: AdmissionRef::__from_scan("a-maintainer"),
//!     opened: date!(2026, 10, 1),
//!     due: date!(2026, 10, 15),
//!     outcome: IntakeOutcome::Answered { by: KnowledgeRef::Adr(adr::adr_missing) },
//! );
//! ```
//!
//! Контроль — решение, которое есть:
//!
//! ```
//! # use dacc_core::{date, AdmissionRef, AdrRef, NonEmptyStr};
//! # use dacc_work::{intake, IntakeKind, IntakeOutcome, KnowledgeRef};
//! # mod adr { use dacc_core::AdrRef; pub const adr_real: AdrRef = AdrRef::__from_scan("adr-real"); }
//! intake!("i-006",
//!     title: NonEmptyStr::new("Нужен ли экспорт?"),
//!     kind: IntakeKind::Question,
//!     source: NonEmptyStr::new("пилот nerpa"),
//!     owner: AdmissionRef::__from_scan("a-maintainer"),
//!     opened: date!(2026, 10, 1),
//!     due: date!(2026, 10, 15),
//!     outcome: IntakeOutcome::Answered { by: KnowledgeRef::Adr(adr::adr_real) },
//! );
//! assert!(matches!(INTAKE.outcome, IntakeOutcome::Answered { by } if by.as_str() == "adr-real"));
//! ```
//!
//! ## Ответ несуществующей спецификацией
//!
//! ```compile_fail,E0425
//! # use dacc_core::{date, AdmissionRef, NonEmptyStr};
//! # use dacc_work::{intake, IntakeKind, IntakeOutcome, KnowledgeRef};
//! # mod rfc { use dacc_core::RfcRef; pub const rfc_real: RfcRef = RfcRef::__from_scan("rfc-real"); }
//! intake!("i-007",
//!     title: NonEmptyStr::new("Нужен ли экспорт?"),
//!     kind: IntakeKind::Question,
//!     source: NonEmptyStr::new("пилот nerpa"),
//!     owner: AdmissionRef::__from_scan("a-maintainer"),
//!     opened: date!(2026, 10, 1),
//!     due: date!(2026, 10, 15),
//!     outcome: IntakeOutcome::Answered { by: KnowledgeRef::Rfc(rfc::rfc_missing) },
//! );
//! ```
//!
//! Контроль — спецификация, которая есть:
//!
//! ```
//! # use dacc_core::{date, AdmissionRef, NonEmptyStr};
//! # use dacc_work::{intake, IntakeKind, IntakeOutcome, KnowledgeRef};
//! # mod rfc { use dacc_core::RfcRef; pub const rfc_real: RfcRef = RfcRef::__from_scan("rfc-real"); }
//! intake!("i-007",
//!     title: NonEmptyStr::new("Нужен ли экспорт?"),
//!     kind: IntakeKind::Question,
//!     source: NonEmptyStr::new("пилот nerpa"),
//!     owner: AdmissionRef::__from_scan("a-maintainer"),
//!     opened: date!(2026, 10, 1),
//!     due: date!(2026, 10, 15),
//!     outcome: IntakeOutcome::Answered { by: KnowledgeRef::Rfc(rfc::rfc_real) },
//! );
//! assert!(matches!(INTAKE.outcome, IntakeOutcome::Answered { by } if by.as_str() == "rfc-real"));
//! ```
//!
//! ## Ответ несуществующим инвариантом
//!
//! ```compile_fail,E0425
//! # use dacc_core::{date, AdmissionRef, NonEmptyStr};
//! # use dacc_work::{intake, IntakeKind, IntakeOutcome, KnowledgeRef};
//! # mod invariant { use dacc_core::InvariantRef; pub const i_real: InvariantRef = InvariantRef::__from_scan("i-real"); }
//! intake!("i-008",
//!     title: NonEmptyStr::new("Нужен ли экспорт?"),
//!     kind: IntakeKind::Question,
//!     source: NonEmptyStr::new("пилот nerpa"),
//!     owner: AdmissionRef::__from_scan("a-maintainer"),
//!     opened: date!(2026, 10, 1),
//!     due: date!(2026, 10, 15),
//!     outcome: IntakeOutcome::Answered { by: KnowledgeRef::Invariant(invariant::i_missing) },
//! );
//! ```
//!
//! Контроль — инвариант, который есть:
//!
//! ```
//! # use dacc_core::{date, AdmissionRef, NonEmptyStr};
//! # use dacc_work::{intake, IntakeKind, IntakeOutcome, KnowledgeRef};
//! # mod invariant { use dacc_core::InvariantRef; pub const i_real: InvariantRef = InvariantRef::__from_scan("i-real"); }
//! intake!("i-008",
//!     title: NonEmptyStr::new("Нужен ли экспорт?"),
//!     kind: IntakeKind::Question,
//!     source: NonEmptyStr::new("пилот nerpa"),
//!     owner: AdmissionRef::__from_scan("a-maintainer"),
//!     opened: date!(2026, 10, 1),
//!     due: date!(2026, 10, 15),
//!     outcome: IntakeOutcome::Answered { by: KnowledgeRef::Invariant(invariant::i_real) },
//! );
//! assert!(matches!(INTAKE.outcome, IntakeOutcome::Answered { by } if by.as_str() == "i-real"));
//! ```
//!
//! ## Работа Request при заявке «отвечено»
//!
//! Как и решённая решением, отвеченная заявка работой не становится: сверка
//! работ с заявками не сходится, а утверждение, которое порождает скан, не
//! вычисляется.
//!
//! ```compile_fail,E0080
//! # use dacc_core::{date, AdmissionRef, AdrRef, BlastRadius, IntakeRef, NonEmptyStr};
//! # use dacc_work::{intake, intakes_reconciled, IntakeKind, IntakeOutcome, KnowledgeRef, WorkItem, WorkOrigin};
//! # dacc_core::declare_taxonomy! { Subsystem => [Work] }
//! # intake!("i-001",
//! #     title: NonEmptyStr::new("Нужен экспорт"),
//! #     kind: IntakeKind::Request,
//! #     source: NonEmptyStr::new("пилот nerpa"),
//! #     owner: AdmissionRef::__from_scan("a-maintainer"),
//! #     opened: date!(2026, 10, 1),
//! #     due: date!(2026, 10, 15),
//! #     outcome: IntakeOutcome::Answered { by: KnowledgeRef::Adr(AdrRef::__from_scan("adr-real")) },
//! # );
//! const ITEM: WorkItem = WorkItem { id: "w-001", title: NonEmptyStr::new("Экспорт"), slice: dacc_core::SliceRef::__from_scan("s-001"), origin: WorkOrigin::Request(IntakeRef::__from_scan("i-001")), taxon: Subsystem::Work, radius: BlastRadius::Local, outcome: NonEmptyStr::new("готово"), optional: dacc_work::WorkItemOptional::NONE, };
//! const _: () = assert!(intakes_reconciled(&[&INTAKE], &[&ITEM]));
//! ```
//!
//! Контроль — та же заявка и работа без происхождения Request:
//!
//! ```
//! # use dacc_core::{date, AdmissionRef, AdrRef, BlastRadius, NonEmptyStr};
//! # use dacc_work::{intake, intakes_reconciled, IntakeKind, IntakeOutcome, KnowledgeRef, WorkItem, WorkOrigin};
//! # dacc_core::declare_taxonomy! { Subsystem => [Work] }
//! # intake!("i-001",
//! #     title: NonEmptyStr::new("Нужен экспорт"),
//! #     kind: IntakeKind::Request,
//! #     source: NonEmptyStr::new("пилот nerpa"),
//! #     owner: AdmissionRef::__from_scan("a-maintainer"),
//! #     opened: date!(2026, 10, 1),
//! #     due: date!(2026, 10, 15),
//! #     outcome: IntakeOutcome::Answered { by: KnowledgeRef::Adr(AdrRef::__from_scan("adr-real")) },
//! # );
//! const ITEM: WorkItem = WorkItem { id: "w-001", title: NonEmptyStr::new("Экспорт"), slice: dacc_core::SliceRef::__from_scan("s-001"), origin: WorkOrigin::Toil { justification: NonEmptyStr::new("рутина") }, taxon: Subsystem::Work, radius: BlastRadius::Local, outcome: NonEmptyStr::new("готово"), optional: dacc_work::WorkItemOptional::NONE, };
//! const _: () = assert!(intakes_reconciled(&[&INTAKE], &[&ITEM]));
//! ```
//!
//! ## Работа Request при заявке «принято к сведению»
//!
//! ```compile_fail,E0080
//! # use dacc_core::{date, AdmissionRef, BlastRadius, IntakeRef, NonEmptyStr};
//! # use dacc_work::{intake, intakes_reconciled, IntakeKind, IntakeOutcome, WorkItem, WorkOrigin};
//! # dacc_core::declare_taxonomy! { Subsystem => [Work] }
//! # intake!("i-001",
//! #     title: NonEmptyStr::new("Нужен экспорт"),
//! #     kind: IntakeKind::Observation,
//! #     source: NonEmptyStr::new("пилот nerpa"),
//! #     owner: AdmissionRef::__from_scan("a-maintainer"),
//! #     opened: date!(2026, 10, 1),
//! #     due: date!(2026, 10, 15),
//! #     outcome: IntakeOutcome::Noted { reason: NonEmptyStr::new("действий не нужно") },
//! # );
//! const ITEM: WorkItem = WorkItem { id: "w-001", title: NonEmptyStr::new("Экспорт"), slice: dacc_core::SliceRef::__from_scan("s-001"), origin: WorkOrigin::Request(IntakeRef::__from_scan("i-001")), taxon: Subsystem::Work, radius: BlastRadius::Local, outcome: NonEmptyStr::new("готово"), optional: dacc_work::WorkItemOptional::NONE, };
//! const _: () = assert!(intakes_reconciled(&[&INTAKE], &[&ITEM]));
//! ```
//!
//! Контроль — та же заявка и работа без происхождения Request:
//!
//! ```
//! # use dacc_core::{date, AdmissionRef, BlastRadius, NonEmptyStr};
//! # use dacc_work::{intake, intakes_reconciled, IntakeKind, IntakeOutcome, WorkItem, WorkOrigin};
//! # dacc_core::declare_taxonomy! { Subsystem => [Work] }
//! # intake!("i-001",
//! #     title: NonEmptyStr::new("Нужен экспорт"),
//! #     kind: IntakeKind::Observation,
//! #     source: NonEmptyStr::new("пилот nerpa"),
//! #     owner: AdmissionRef::__from_scan("a-maintainer"),
//! #     opened: date!(2026, 10, 1),
//! #     due: date!(2026, 10, 15),
//! #     outcome: IntakeOutcome::Noted { reason: NonEmptyStr::new("действий не нужно") },
//! # );
//! const ITEM: WorkItem = WorkItem { id: "w-001", title: NonEmptyStr::new("Экспорт"), slice: dacc_core::SliceRef::__from_scan("s-001"), origin: WorkOrigin::Toil { justification: NonEmptyStr::new("рутина") }, taxon: Subsystem::Work, radius: BlastRadius::Local, outcome: NonEmptyStr::new("готово"), optional: dacc_work::WorkItemOptional::NONE, };
//! const _: () = assert!(intakes_reconciled(&[&INTAKE], &[&ITEM]));
//! ```
