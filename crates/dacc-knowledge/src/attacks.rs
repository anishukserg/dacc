//! Атаки на гарантии схемы слоя знания.
//!
//! Каждая атака записана `compile_fail`-тестом с кодом ошибки, и рядом с ней —
//! позитивный контроль той же формы. Без контроля отрицательный тест проходит
//! вакуумно: запись могла не собраться из-за опечатки, а не из-за атакуемого
//! правила. Коды ошибок rustdoc сверяет только в nightly-режиме, поэтому
//! калитка выполняет атаки под `RUSTC_BOOTSTRAP=1` и перед ними пробной атакой
//! проверяет, что сверка работает (решение 12). Без сверки остаётся факт
//! отказа, и от вакуума защищает один контроль.
//!
//! ## E5. Значение чужой оси таксономии там, где ждут подсистему
//!
//! ```compile_fail,E0308
//! dacc_core::declare_taxonomy! { Subsystem => [Storage], Team => [Core] }
//! fn attack(d: &dacc_knowledge::ArchitectureDecision) -> bool {
//!     d.subsystems.contains(&Team::Core)
//! }
//! ```
//!
//! Контроль:
//!
//! ```
//! dacc_core::declare_taxonomy! { Subsystem => [Storage], Team => [Core] }
//! fn control(d: &dacc_knowledge::ArchitectureDecision) -> bool {
//!     d.subsystems.contains(&Subsystem::Storage)
//! }
//! ```
//!
//! ## E6. Пустая строка в непустом списке авторов
//!
//! ```compile_fail,E0080
//! fn attack(d: &mut dacc_knowledge::ArchitectureDecision) {
//!     d.authors = dacc_core::nonempty_str![""];
//! }
//! ```
//!
//! Атака идёт тем путём, каким автор честно строит список, и падает на
//! содержании: пустая строка отвергается вычислением константы (E0080). Прежняя
//! атака `nonempty![""]` (E0308) доказывала лишь несовпадение типов
//! `NonEmpty<&str>` и `NonEmpty<NonEmptyStr>`, а не невыразимость пустого автора.
//!
//! Контроль:
//!
//! ```
//! fn control(d: &mut dacc_knowledge::ArchitectureDecision) {
//!     d.authors = dacc_core::nonempty_str!["Анищук Сергей"];
//! }
//! ```
//!
//! Пустое значение отвергается при вычислении статика, а не в рантайме:
//!
//! ```compile_fail,E0080
//! static AUTHORS: dacc_core::NonEmpty<dacc_core::NonEmptyStr> =
//!     dacc_core::nonempty_str!["  "];
//! ```

//!
//! Инвариант обязан знать свою спецификацию (работа w-invariant-spec-link):
//! запись без `specification` не собирается — поле обязательное по типу.
//!
//! ```compile_fail,E0063
//! dacc_knowledge::invariant!("i-attack",
//!     status: dacc_knowledge::InvariantStatus::Planned,
//!     statement: dacc_core::NonEmptyStr::new("атака"),
//!     rationale: "без спецификации",
//!     enforced_by: &[],
//!     tests: &[],
//! );
//! ```
//!
//! Позитивный контроль: запись со спецификацией собирается и несёт её.
//!
//! ```
//! static SPEC: dacc_core::RfcRef = dacc_core::RfcRef::__from_scan("rfc-attack");
//! dacc_knowledge::invariant!("i-control",
//!     status: dacc_knowledge::InvariantStatus::Planned,
//!     statement: dacc_core::NonEmptyStr::new("контроль"),
//!     rationale: "спецификация названа",
//!     specification: SPEC,
//!     enforced_by: &[],
//!     tests: &[],
//! );
//! ```
//!
//! ## Пустые тесты: «тесты есть» без единого теста
//!
//! Статус `Claimed` говорит «код и тесты есть» (работа w-nonempty-enforcement):
//! запись с пустым `tests` не собирается, `invariant!` проверяет это в `const`.
//!
//! ```compile_fail,E0080
//! static SPEC: dacc_core::RfcRef = dacc_core::RfcRef::__from_scan("rfc-attack");
//! dacc_knowledge::invariant!("i-attack",
//!     status: dacc_knowledge::InvariantStatus::Claimed {
//!         bypass: dacc_core::NonEmptyStr::new("обход"),
//!     },
//!     statement: dacc_core::NonEmptyStr::new("атака"),
//!     rationale: "тестов нет",
//!     specification: SPEC,
//!     enforced_by: &[],
//!     tests: &[],
//! );
//! ```
//!
//! Контроль: `Planned` — «тестов нет» — с пустым `tests` собирается.
//!
//! ```
//! static SPEC: dacc_core::RfcRef = dacc_core::RfcRef::__from_scan("rfc-attack");
//! dacc_knowledge::invariant!("i-control",
//!     status: dacc_knowledge::InvariantStatus::Planned,
//!     statement: dacc_core::NonEmptyStr::new("контроль"),
//!     rationale: "тестов ещё нет",
//!     specification: SPEC,
//!     enforced_by: &[],
//!     tests: &[],
//! );
//! ```
//!
//! То же для статуса «обход опробован»: `Enforced::Adversarial` без атакующих
//! тестов невыразим.
//!
//! ```compile_fail,E0308
//! fn attack() -> dacc_knowledge::Enforced {
//!     dacc_knowledge::Enforced::Adversarial {
//!         bypass: dacc_core::NonEmptyStr::new("обход"),
//!         tests: &[],
//!     }
//! }
//! ```
//!
//! Контроль:
//!
//! ```
//! fn control() -> dacc_knowledge::Enforced {
//!     dacc_knowledge::Enforced::Adversarial {
//!         bypass: dacc_core::NonEmptyStr::new("обход"),
//!         tests: dacc_core::nonempty![dacc_core::AnchorId::__from_scan("a-test")],
//!     }
//! }
//! let _ = control();
//! ```
//!
//! ## Атака и контроль гарантии — разные разметки
//!
//! Контроль, равный атаке, ничего не контролирует: запись, где обе ссылки
//! указывают на одну разметку, не собирается (E0080 при вычислении `static`).
//!
//! ```compile_fail,E0080
//! static ANCHOR: dacc_core::AnchorId = dacc_core::AnchorId::__from_scan("same");
//! dacc_knowledge::guarantee!("g-attack",
//!     promise: dacc_core::NonEmptyStr::new("обещание"),
//!     attack: ANCHOR,
//!     control: ANCHOR,
//! );
//! ```
//!
//! Контроль: разные разметки собираются.
//!
//! ```
//! dacc_knowledge::guarantee!("g-control",
//!     promise: dacc_core::NonEmptyStr::new("обещание"),
//!     attack: dacc_core::AnchorId::__from_scan("attack-a"),
//!     control: dacc_core::AnchorId::__from_scan("control-a"),
//! );
//! assert_eq!(GUARANTEE.id(), "g-control");
//! ```
//!
//! Обойти проверку литералом структуры нельзя: поля закрыты, единственный
//! путь к записи — `Guarantee::new`.
//!
//! ```compile_fail,E0451
//! fn attack() -> dacc_knowledge::Guarantee {
//!     let same = dacc_core::AnchorId::__from_scan("same");
//!     dacc_knowledge::Guarantee {
//!         id: "g-attack",
//!         promise: dacc_core::NonEmptyStr::new("обещание"),
//!         attack: same,
//!         control: same,
//!     }
//! }
//! ```
//!
//! Контроль: конструктор с разными разметками доступен.
//!
//! ```
//! let g = dacc_knowledge::Guarantee::new(
//!     "g-control",
//!     dacc_core::NonEmptyStr::new("обещание"),
//!     dacc_core::AnchorId::__from_scan("attack-a"),
//!     dacc_core::AnchorId::__from_scan("control-a"),
//! );
//! assert!(!g.attack().same_as(g.control()));
//! ```
