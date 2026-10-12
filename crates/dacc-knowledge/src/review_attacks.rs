//! Атаки инвариантов проверки (решение 66, работа w-review-links): каждая —
//! `compile_fail` с кодом ошибки и позитивный контроль той же формы, чтобы
//! атака не прошла вакуумно. Порождённые сканом модули `work` и `admission`
//! в тестах заменены двумя константами: настоящие ссылки на них — пути, и
//! несуществующий путь не собирается.
//!
//! Пустой текст находки и пустое пояснение здесь не атакуются: их держит
//! `NonEmptyStr`, и атаки на него уже стоят в [`crate::attacks`].
//!
//! ## Проверка несуществующей работы
//!
//! ```compile_fail,E0425
//! use dacc_core::{date, nonempty_str, AdmissionRef, NonEmptyStr, WorkRef};
//! use dacc_knowledge::{review, Reviewer};
//! mod work { use dacc_core::WorkRef; pub const w_real: WorkRef = WorkRef::__from_scan("w-real"); }
//! mod admission { use dacc_core::AdmissionRef; pub const a_real: AdmissionRef = AdmissionRef::__from_scan("a-real"); }
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: work::w_missing,
//!     reviewer: Reviewer::Profile(admission::a_real),
//!     findings: &[],
//!     authors: nonempty_str!["Рецензент"],
//!     decided_at: date!(2026, 10, 12),
//! );
//! ```
//!
//! Контроль — существующая работа:
//!
//! ```
//! use dacc_core::{date, nonempty_str, AdmissionRef, NonEmptyStr, WorkRef};
//! use dacc_knowledge::{review, Reviewer};
//! mod work { use dacc_core::WorkRef; pub const w_real: WorkRef = WorkRef::__from_scan("w-real"); }
//! mod admission { use dacc_core::AdmissionRef; pub const a_real: AdmissionRef = AdmissionRef::__from_scan("a-real"); }
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: work::w_real,
//!     reviewer: Reviewer::Profile(admission::a_real),
//!     findings: &[],
//!     authors: nonempty_str!["Рецензент"],
//!     decided_at: date!(2026, 10, 12),
//! );
//! assert_eq!(REVIEW.work.as_str(), "w-real");
//! ```
//!
//! ## Неизвестный профиль проверяющего
//!
//! ```compile_fail,E0425
//! use dacc_core::{date, nonempty_str, AdmissionRef, NonEmptyStr, WorkRef};
//! use dacc_knowledge::{review, Reviewer};
//! mod work { use dacc_core::WorkRef; pub const w_real: WorkRef = WorkRef::__from_scan("w-real"); }
//! mod admission { use dacc_core::AdmissionRef; pub const a_real: AdmissionRef = AdmissionRef::__from_scan("a-real"); }
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: work::w_real,
//!     reviewer: Reviewer::Profile(admission::a_stranger),
//!     findings: &[],
//!     authors: nonempty_str!["Рецензент"],
//!     decided_at: date!(2026, 10, 12),
//! );
//! ```
//!
//! Контроль — профиль, который есть:
//!
//! ```
//! use dacc_core::{date, nonempty_str, AdmissionRef, NonEmptyStr, WorkRef};
//! use dacc_knowledge::{review, Reviewer};
//! mod work { use dacc_core::WorkRef; pub const w_real: WorkRef = WorkRef::__from_scan("w-real"); }
//! mod admission { use dacc_core::AdmissionRef; pub const a_real: AdmissionRef = AdmissionRef::__from_scan("a-real"); }
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: work::w_real,
//!     reviewer: Reviewer::Profile(admission::a_real),
//!     findings: &[],
//!     authors: nonempty_str!["Рецензент"],
//!     decided_at: date!(2026, 10, 12),
//! );
//! assert_eq!(REVIEW.reviewer.profile().map(|p| p.as_str()), Some("a-real"));
//! ```
//!
//! ## Проверяющий — не профиль допуска
//!
//! Ссылка на работу на месте профиля допуска внутри `Reviewer::Profile` не
//! подходит по типу: независимость решают профили.
//!
//! ```compile_fail,E0308
//! use dacc_core::{date, nonempty_str, NonEmptyStr, WorkRef};
//! use dacc_knowledge::{review, Reviewer};
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: WorkRef::__from_scan("w-real"),
//!     reviewer: Reviewer::Profile(WorkRef::__from_scan("w-real")),
//!     findings: &[],
//!     authors: nonempty_str!["Рецензент"],
//!     decided_at: date!(2026, 10, 12),
//! );
//! ```
//!
//! Контроль — профиль допуска в `Reviewer::Profile`:
//!
//! ```
//! use dacc_core::{date, nonempty_str, AdmissionRef, NonEmptyStr, WorkRef};
//! use dacc_knowledge::{review, Reviewer};
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: WorkRef::__from_scan("w-real"),
//!     reviewer: Reviewer::Profile(AdmissionRef::__from_scan("a-real")),
//!     findings: &[],
//!     authors: nonempty_str!["Рецензент"],
//!     decided_at: date!(2026, 10, 12),
//! );
//! assert!(!REVIEW.has_open_findings());
//! ```
//!
//! ## Посторонний проверяющий не получает профиля
//!
//! Проверяющий вне реестра допуска записывается `Reviewer::Outside` и не
//! приписывается чужому профилю; строка таблицы несёт `reviewer: None`, и
//! приземление независимость такой проверкой не засчитывает. Контроль:
//!
//! ```
//! use dacc_core::{date, nonempty_str, NonEmptyStr, WorkRef};
//! use dacc_knowledge::{review, ReviewLink, Reviewer};
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: WorkRef::__from_scan("w-real"),
//!     reviewer: Reviewer::Outside { name: NonEmptyStr::new("Reviewer C") },
//!     findings: &[],
//!     authors: nonempty_str!["Reviewer C"],
//!     decided_at: date!(2026, 10, 12),
//! );
//! assert!(REVIEW.reviewer.profile().is_none());
//! assert!(ReviewLink::of(&REVIEW).reviewer.is_none());
//! ```
//!
//! ## Проверка без проверяющего
//!
//! Проверяющий обязателен: запись без `reviewer` не собирается.
//!
//! ```compile_fail,E0063
//! use dacc_core::{date, nonempty_str, NonEmptyStr, WorkRef};
//! use dacc_knowledge::{review, Reviewer};
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: WorkRef::__from_scan("w-real"),
//!     findings: &[],
//!     authors: nonempty_str!["Рецензент"],
//!     decided_at: date!(2026, 10, 12),
//! );
//! ```
//!
//! Контроль — полная запись с проверяющим собрана в предыдущем разделе. Та же
//! форма для работы: запись без `work` тоже не собирается.
//!
//! ```compile_fail,E0063
//! use dacc_core::{date, nonempty_str, AdmissionRef, NonEmptyStr};
//! use dacc_knowledge::{review, Reviewer};
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     reviewer: Reviewer::Profile(AdmissionRef::__from_scan("a-real")),
//!     findings: &[],
//!     authors: nonempty_str!["Рецензент"],
//!     decided_at: date!(2026, 10, 12),
//! );
//! ```
//!
//! ## Решённая находка без пояснения
//!
//! «Решена» несёт пояснение, как именно: вариант без `note` не собирается.
//!
//! ```compile_fail,E0063
//! use dacc_core::NonEmptyStr;
//! use dacc_knowledge::{Finding, FindingState};
//! const FINDING: Finding = Finding {
//!     text: NonEmptyStr::new("Зазор в проверке"),
//!     state: FindingState::Resolved {},
//! };
//! ```
//!
//! Контроль:
//!
//! ```
//! use dacc_core::NonEmptyStr;
//! use dacc_knowledge::{Finding, FindingState};
//! const FINDING: Finding = Finding {
//!     text: NonEmptyStr::new("Зазор в проверке"),
//!     state: FindingState::Resolved { note: NonEmptyStr::new("закрыт работой w-x") },
//! };
//! assert!(matches!(FINDING.state, FindingState::Resolved { .. }));
//! ```
//!
//! ## Открытая находка в проверке, объявленной чистой
//!
//! Утверждение «открытых находок нет» вычисляет компилятор: открытая находка
//! делает его ложным (E0080), и признак `has_open_findings` строки таблицы
//! `REVIEW_LINKS` берётся из той же функции.
//!
//! ```compile_fail,E0080
//! use dacc_core::{date, nonempty_str, AdmissionRef, NonEmptyStr, WorkRef};
//! use dacc_knowledge::{review, Finding, FindingState, Reviewer};
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: WorkRef::__from_scan("w-real"),
//!     reviewer: Reviewer::Profile(AdmissionRef::__from_scan("a-real")),
//!     findings: &[Finding { text: NonEmptyStr::new("Зазор"), state: FindingState::Open }],
//!     authors: nonempty_str!["Рецензент"],
//!     decided_at: date!(2026, 10, 12),
//! );
//! const _: () = assert!(!REVIEW.has_open_findings());
//! ```
//!
//! Контроль — та же находка решена, и таблица берёт её как закрытую:
//!
//! ```
//! use dacc_core::{date, nonempty_str, AdmissionRef, NonEmptyStr, WorkRef};
//! use dacc_knowledge::{review, Finding, FindingState, ReviewLink, Reviewer};
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: WorkRef::__from_scan("w-real"),
//!     reviewer: Reviewer::Profile(AdmissionRef::__from_scan("a-real")),
//!     findings: &[Finding {
//!         text: NonEmptyStr::new("Зазор"),
//!         state: FindingState::Resolved { note: NonEmptyStr::new("закрыт") },
//!     }],
//!     authors: nonempty_str!["Рецензент"],
//!     decided_at: date!(2026, 10, 12),
//! );
//! const _: () = assert!(!REVIEW.has_open_findings());
//! assert!(!ReviewLink::of(&REVIEW).has_open_findings);
//! assert!(ReviewLink::of(&REVIEW).reviewer.is_some());
//! ```
