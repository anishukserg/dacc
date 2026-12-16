//! Атаки контрактов слоя работы: каждая пара — атака `compile_fail` с кодом
//! ошибки и позитивный контроль той же формы (решение 41). Разметка стоит на
//! самих записях: гарантия и инвариант ссылаются на атаку путём к константе,
//! и удаление атаки ломает ссылку обычной ошибкой компилятора.

/// Атака контракта «уборка ссылается только на замещённое решение»: уборка по
/// ссылке живого решения не набирается.
///
/// ```compile_fail,E0308
/// fn attack(live: dacc_core::AdrRef) -> dacc_work::WorkOrigin {
///     dacc_work::WorkOrigin::Retirement(live)
/// }
/// ```
#[dacc_derive::doc_anchor(id = "attack-retirement-live-ref")]
#[derive(Debug)]
pub struct AttackRetirementLiveRef;

/// Позитивный контроль: уборка по ссылке замещённого решения набирается.
///
/// ```
/// fn control(retired: dacc_core::SupersededRef) -> dacc_work::WorkOrigin {
///     dacc_work::WorkOrigin::Retirement(retired)
/// }
/// ```
#[dacc_derive::doc_anchor(id = "control-retirement-superseded-ref")]
#[derive(Debug)]
pub struct ControlRetirementSupersededRef;

/// Атака контракта «исследование не приземляет код»: поле `lands_code` у
/// происхождения Inquiry не набирается.
///
/// ```compile_fail,E0559
/// use dacc_core::nonempty_str;
/// fn attack() -> dacc_work::WorkOrigin {
///     dacc_work::WorkOrigin::Inquiry {
///         question: *nonempty_str!["Нужен ли CI?"].first(),
///         produces: dacc_work::InquiryOutcome::Adr,
///         timebox_days: std::num::NonZeroU16::new(5).unwrap(),
///         lands_code: true,
///     }
/// }
/// ```
#[dacc_derive::doc_anchor(id = "attack-inquiry-lands-code")]
#[derive(Debug)]
pub struct AttackInquiryLandsCode;

/// Позитивный контроль: исследование без поля приземления кода набирается и
/// честно отвечает `lands_code() == false`.
///
/// ```
/// use dacc_core::nonempty_str;
/// fn control() -> dacc_work::WorkOrigin {
///     dacc_work::WorkOrigin::Inquiry {
///         question: *nonempty_str!["Нужен ли CI?"].first(),
///         produces: dacc_work::InquiryOutcome::Adr,
///         timebox_days: std::num::NonZeroU16::new(5).unwrap(),
///     }
/// }
/// assert!(!control().lands_code());
/// ```
#[dacc_derive::doc_anchor(id = "control-inquiry-timeboxed")]
#[derive(Debug)]
pub struct ControlInquiryTimeboxed;

/// Атака контракта «долг имеет условие погашения»: обязательство без
/// `discharge` не набирается.
///
/// ```compile_fail,E0063
/// use dacc_core::{nonempty_str, NonEmptyStr};
/// use dacc_work::Obligation;
/// static OBLIGATION: Obligation = Obligation {
///     id: "o-fix-x",
///     title: NonEmptyStr::new("Перейти на …"),
///     criteria: nonempty_str!["названа мера решения"],
///     optional: dacc_work::ObligationOptional::NONE,
/// };
/// ```
#[dacc_derive::doc_anchor(id = "attack-obligation-without-discharge")]
#[derive(Debug)]
pub struct AttackObligationWithoutDischarge;

/// Позитивный контроль: обязательство с условием погашения набирается.
///
/// ```
/// use dacc_core::{nonempty_str, NonEmptyStr};
/// use dacc_work::{Discharge, Obligation};
/// static OBLIGATION: Obligation = Obligation {
///     id: "o-fix-x",
///     title: NonEmptyStr::new("Перейти на …"),
///     discharge: Discharge::Obligation,
///     criteria: nonempty_str!["названа мера решения"],
///     optional: dacc_work::ObligationOptional::NONE,
/// };
/// assert!(matches!(OBLIGATION.discharge, Discharge::Obligation));
/// ```
#[dacc_derive::doc_anchor(id = "control-obligation-with-discharge")]
#[derive(Debug)]
pub struct ControlObligationWithDischarge;
