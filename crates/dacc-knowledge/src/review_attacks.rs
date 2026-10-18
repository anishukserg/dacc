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
//! use dacc_knowledge::{review, Reviewed, Reviewer};
//! mod work { use dacc_core::WorkRef; pub const w_real: WorkRef = WorkRef::__from_scan("w-real"); }
//! mod admission { use dacc_core::AdmissionRef; pub const a_real: AdmissionRef = AdmissionRef::__from_scan("a-real"); }
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: work::w_missing,
//!     reviewer: Reviewer::Profile(admission::a_real),
//!     reviewed: Reviewed::Unbound,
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
//! use dacc_knowledge::{review, Reviewed, Reviewer};
//! mod work { use dacc_core::WorkRef; pub const w_real: WorkRef = WorkRef::__from_scan("w-real"); }
//! mod admission { use dacc_core::AdmissionRef; pub const a_real: AdmissionRef = AdmissionRef::__from_scan("a-real"); }
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: work::w_real,
//!     reviewer: Reviewer::Profile(admission::a_real),
//!     reviewed: Reviewed::Unbound,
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
//! use dacc_knowledge::{review, Reviewed, Reviewer};
//! mod work { use dacc_core::WorkRef; pub const w_real: WorkRef = WorkRef::__from_scan("w-real"); }
//! mod admission { use dacc_core::AdmissionRef; pub const a_real: AdmissionRef = AdmissionRef::__from_scan("a-real"); }
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: work::w_real,
//!     reviewer: Reviewer::Profile(admission::a_stranger),
//!     reviewed: Reviewed::Unbound,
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
//! use dacc_knowledge::{review, Reviewed, Reviewer};
//! mod work { use dacc_core::WorkRef; pub const w_real: WorkRef = WorkRef::__from_scan("w-real"); }
//! mod admission { use dacc_core::AdmissionRef; pub const a_real: AdmissionRef = AdmissionRef::__from_scan("a-real"); }
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: work::w_real,
//!     reviewer: Reviewer::Profile(admission::a_real),
//!     reviewed: Reviewed::Unbound,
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
//! use dacc_knowledge::{review, Reviewed, Reviewer};
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: WorkRef::__from_scan("w-real"),
//!     reviewer: Reviewer::Profile(WorkRef::__from_scan("w-real")),
//!     reviewed: Reviewed::Unbound,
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
//! use dacc_knowledge::{review, Reviewed, Reviewer};
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: WorkRef::__from_scan("w-real"),
//!     reviewer: Reviewer::Profile(AdmissionRef::__from_scan("a-real")),
//!     reviewed: Reviewed::Unbound,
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
//! use dacc_knowledge::{review, ReviewLink, Reviewed, Reviewer};
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: WorkRef::__from_scan("w-real"),
//!     reviewer: Reviewer::Outside { name: NonEmptyStr::new("Reviewer C") },
//!     reviewed: Reviewed::Unbound,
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
//! use dacc_knowledge::{review, Reviewed, Reviewer};
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: WorkRef::__from_scan("w-real"),
//!     reviewed: Reviewed::Unbound,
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
//! use dacc_knowledge::{review, Reviewed, Reviewer};
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     reviewer: Reviewer::Profile(AdmissionRef::__from_scan("a-real")),
//!     reviewed: Reviewed::Unbound,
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
//! use dacc_knowledge::{review, Finding, FindingState, Reviewed, Reviewer};
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: WorkRef::__from_scan("w-real"),
//!     reviewer: Reviewer::Profile(AdmissionRef::__from_scan("a-real")),
//!     reviewed: Reviewed::Unbound,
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
//! use dacc_knowledge::{review, Finding, FindingState, ReviewLink, Reviewed, Reviewer};
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: WorkRef::__from_scan("w-real"),
//!     reviewer: Reviewer::Profile(AdmissionRef::__from_scan("a-real")),
//!     reviewed: Reviewed::Unbound,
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

//!
//! ## Хэш прочитанного коммита
//!
//! Запись называет коммит, который читал проверяющий (ADR-2026-066, работа
//! w-review-binds-tree). Форма хэша — от 7 до 40 строчных шестнадцатеричных
//! знаков — проверяется при сборке: опечатка вместо хэша запись не собирает
//! (E0080). Нешестнадцатеричный знак:
//!
//! ```compile_fail,E0080
//! use dacc_core::{date, nonempty_str, NonEmptyStr, WorkRef, AdmissionRef};
//! use dacc_knowledge::{review, CommitSha, Reviewed, Reviewer};
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: WorkRef::__from_scan("w-real"),
//!     reviewer: Reviewer::Profile(AdmissionRef::__from_scan("a-real")),
//!     reviewed: Reviewed::Commit(CommitSha::new("0123xyz")),
//!     findings: &[],
//!     authors: nonempty_str!["Рецензент"],
//!     decided_at: date!(2026, 10, 12),
//! );
//! ```
//!
//! Заглавные буквы: git печатает строчные, и сравнение хэшей в записи — по
//! тексту.
//!
//! ```compile_fail,E0080
//! use dacc_knowledge::CommitSha;
//! const SHA: CommitSha = CommitSha::new("ABCDEF1");
//! ```
//!
//! Слишком короткий хэш — не определяет коммит:
//!
//! ```compile_fail,E0080
//! use dacc_knowledge::CommitSha;
//! const SHA: CommitSha = CommitSha::new("abc123");
//! ```
//!
//! Слишком длинный — длиннее SHA-1:
//!
//! ```compile_fail,E0080
//! use dacc_knowledge::CommitSha;
//! const SHA: CommitSha = CommitSha::new("0123456789abcdef0123456789abcdef012345678");
//! ```
//!
//! Контроль — хэши допустимых длин и форм собираются, запись несёт названный
//! коммит, а строка таблицы связей — его же:
//!
//! ```
//! use dacc_core::{date, nonempty_str, AdmissionRef, NonEmptyStr, WorkRef};
//! use dacc_knowledge::{review, CommitSha, ReviewLink, Reviewed, Reviewer};
//! const SHORT: CommitSha = CommitSha::new("abc1234");
//! const FULL: CommitSha = CommitSha::new("0123456789abcdef0123456789abcdef01234567");
//! assert_eq!(SHORT.as_str(), "abc1234");
//! assert_eq!(FULL.as_str().len(), CommitSha::LONGEST);
//! review!("v-001",
//!     title: NonEmptyStr::new("Проверка"),
//!     angle: NonEmptyStr::new("угол"),
//!     work: WorkRef::__from_scan("w-real"),
//!     reviewer: Reviewer::Profile(AdmissionRef::__from_scan("a-real")),
//!     reviewed: Reviewed::Commit(SHORT),
//!     findings: &[],
//!     authors: nonempty_str!["Рецензент"],
//!     decided_at: date!(2026, 10, 12),
//! );
//! assert_eq!(REVIEW.reviewed.commit(), Some(SHORT));
//! assert_eq!(ReviewLink::of(&REVIEW).reviewed, Some(SHORT));
//! assert_eq!(Reviewed::Unbound.commit(), None);
//! ```
//!
//! ## Проверка без прочитанного коммита
//!
//! Поле обязательно: запись, не называющая ни коммита, ни `Reviewed::Unbound`,
//! не собирается, поэтому непривязанная проверка — осознанное решение, а не
//! забытое поле.
//!
//! ```compile_fail,E0063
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
//! ```
//!
//! Контроль — та же запись с `reviewed: Reviewed::Unbound` собрана выше, в
//! разделе о проверяющем-постороннем, и строка таблицы связей несёт `None`.
