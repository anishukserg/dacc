//! Входящий поток (решение 65, работа w-intake-record): заявка, вопрос,
//! наблюдение или предложение — запись реестра, а не строка таблицы в
//! WATCHLIST. У записи есть вид, источник, владелец, даты открытия и срока и
//! исход; работа, выросшая из заявки, называет её происхождением
//! [`WorkOrigin::Request`](crate::WorkOrigin::Request).
//!
//! Что держит тип, что константа, что сверка:
//!
//! - срок не раньше даты открытия, у предложения есть текст, а исход «принято к
//!   сведению» стоит только у наблюдения — `const`-проверки в
//!   [`Intake::__record`], то есть ошибка вычисления константы;
//! - ответ записью знания ([`KnowledgeRef`]) — типизированная ссылка на
//!   решение, спецификацию или инвариант: несуществующая запись не
//!   резолвится (E0425);
//! - исход «стала работой» и происхождение работы сходятся в обе стороны —
//!   [`intakes_reconciled`], утверждение которого порождает скан.
//!
//! Владелец — ссылка на профиль допуска ([`AdmissionRef`]): профили уже есть в
//! реестре, и владелец заявки — исполнитель с названной идентичностью, а не
//! свободная строка. Источник — текст: заявка приходит и снаружи реестра.

use dacc_core::{
    date::CalendarDate, AdmissionRef, AdrRef, InvariantRef, NonEmptyStr, RfcRef, WorkRef,
};

use crate::{schema::slug_eq, WorkItem, WorkOrigin};

/// Вид входящего.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum IntakeKind {
    Request,
    Question,
    Observation,
    /// Предложение: текст через `include_str!` обязателен.
    Proposal,
}

/// Запись знания, которая ответила на заявку (решение 69): решение,
/// спецификация или инвариант. Каждый вариант несёт типизированную ссылку своего
/// вида, поэтому удалённая или опечатанная запись не собирается.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum KnowledgeRef {
    Adr(AdrRef),
    Rfc(RfcRef),
    Invariant(InvariantRef),
}

impl KnowledgeRef {
    /// Slug записи знания, как он записан в имени её файла.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Adr(adr) => adr.as_str(),
            Self::Rfc(rfc) => rfc.as_str(),
            Self::Invariant(invariant) => invariant.as_str(),
        }
    }
}

/// Исход заявки: пока не решена (`Open`) или закрыта одним из пяти исходов.
/// Закрытый исход срока не имеет: калитка судит срок только открытой заявки.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum IntakeOutcome {
    Open,
    /// Стала работой; работа обязана иметь происхождение `Request` на эту заявку.
    BecameWork(WorkRef),
    DecidedBy(AdrRef),
    /// Отвечена записью знания: решением, спецификацией или инвариантом
    /// (решение 69). `DecidedBy` остаётся частным случаем для решений.
    Answered {
        by: KnowledgeRef,
    },
    /// Принято к сведению, действий не требует. Только для вида
    /// [`IntakeKind::Observation`]: у другого вида запись не собирается.
    Noted {
        reason: NonEmptyStr,
    },
    Rejected {
        reason: NonEmptyStr,
    },
}

/// Входящая заявка. Записывается макросом [`intake!`](crate::intake!).
#[derive(Debug)]
pub struct Intake {
    pub id: &'static str,
    pub title: NonEmptyStr,
    pub kind: IntakeKind,
    /// Кто или откуда пришло.
    pub source: NonEmptyStr,
    /// Профиль допуска владельца.
    pub owner: AdmissionRef,
    pub opened: CalendarDate,
    /// Срок: не раньше даты открытия.
    pub due: CalendarDate,
    pub outcome: IntakeOutcome,
    /// Текст предложения; у предложения обязателен.
    pub text: Option<&'static str>,
}

/// Срок не раньше даты открытия.
#[must_use]
pub const fn due_not_before_opened(opened: CalendarDate, due: CalendarDate) -> bool {
    opened.is_not_after(due)
}

impl Intake {
    /// Единственный путь макроса к записи: проверки инвариантов записи в
    /// `const`-контексте, поэтому нарушение — ошибка компиляции.
    #[doc(hidden)]
    #[expect(
        clippy::too_many_arguments,
        reason = "поля записи intake! — по параметру на поле; проверки записи идут в const-контексте"
    )]
    #[must_use]
    pub const fn __record(
        id: &'static str,
        title: NonEmptyStr,
        kind: IntakeKind,
        source: NonEmptyStr,
        owner: AdmissionRef,
        opened: CalendarDate,
        due: CalendarDate,
        outcome: IntakeOutcome,
        text: Option<&'static str>,
    ) -> Self {
        assert!(
            due_not_before_opened(opened, due),
            "dacc: the due date of an intake is before its opened date"
        );
        assert!(
            text.is_some() || !matches!(kind, IntakeKind::Proposal),
            "dacc: a Proposal intake needs `text: include_str!(...)`"
        );
        assert!(
            !matches!(outcome, IntakeOutcome::Noted { .. })
                || matches!(kind, IntakeKind::Observation),
            "dacc: the Noted outcome is valid only for an Observation intake"
        );
        Self {
            id,
            title,
            kind,
            source,
            owner,
            opened,
            due,
            outcome,
            text,
        }
    }
}

/// Регистрация входящего. Файл обязан называться по slug-идентификатору
/// (`i-pilot-watchlist.rs`), а slug — первый аргумент. Поля идут в порядке
/// `title`, `kind`, `source`, `owner`, `opened`, `due`, `outcome`, затем
/// необязательное `text: include_str!("…")` — у предложения оно обязательно.
///
/// Даты пишутся как везде в реестре — `date!(2026, 10, 1)` или
/// `dacc_core::date!(2026, 10, 1)` с литералами: макрос вызывает настоящий
/// `date!` (несуществующая дата не собирается), а для сравнения срока берёт те
/// же три литерала в [`CalendarDate`] — `NaiveDate` в `const` не сравнить.
///
/// Секции необязательных полей после `;` у `intake!` нет: порядок полей
/// закреплён, как у `rule!` (ADR-2026-076).
#[macro_export]
macro_rules! intake {
    ($id:literal,
     title: $title:expr, kind: $kind:expr, source: $source:expr, owner: $owner:expr,
     opened: $($open:ident)::+ ! ($oy:literal, $om:literal, $od:literal),
     due: $($due:ident)::+ ! ($dy:literal, $dm:literal, $dd:literal),
     outcome: $outcome:expr
     $(, text: include_str!($text:literal))? $(,)?) => {
        /// Запись входящего этого файла.
        pub static INTAKE: $crate::Intake = {
            let _ = $($open)::+ ! ($oy, $om, $od);
            let _ = $($due)::+ ! ($dy, $dm, $dd);
            let text: Option<&'static str> = None;
            $(let text = Some(include_str!($text));)?
            $crate::Intake::__record(
                $id,
                $title,
                $kind,
                $source,
                $owner,
                $crate::CalendarDate::new($oy, $om, $od),
                $crate::CalendarDate::new($dy, $dm, $dd),
                $outcome,
                text,
            )
        };
    };
}

/// Исход «стала работой» и происхождение работы сходятся в обе стороны.
///
/// - Заявка с исходом `BecameWork(w)`: происхождение `w` — `Request` на эту
///   заявку.
/// - Работа с происхождением `Request(i)`: исход `i` — `BecameWork` на эту
///   работу или `Open`. `Open` допущен ради порядка планирования: заявка и
///   работа из неё попадают в один коммит, и исход дописывается следом.
///   `DecidedBy`, `Answered`, `Noted` и `Rejected` с работой не сходятся.
///
/// Функция `const`: скан порождает утверждение, и расхождение — ошибка
/// вычисления константы, а не находка валидатора.
#[must_use]
pub const fn intakes_reconciled(intakes: &[&Intake], work: &[&WorkItem]) -> bool {
    let mut i = 0;
    while i < intakes.len() {
        if !became_work_originates(intakes[i], work) {
            return false;
        }
        i += 1;
    }
    let mut j = 0;
    while j < work.len() {
        if !request_agrees_with_outcome(work[j], intakes) {
            return false;
        }
        j += 1;
    }
    true
}

const fn became_work_originates(intake: &Intake, work: &[&WorkItem]) -> bool {
    let IntakeOutcome::BecameWork(target) = intake.outcome else {
        return true;
    };
    let mut j = 0;
    while j < work.len() {
        if slug_eq(work[j].id, target.as_str()) {
            return matches!(
                work[j].origin,
                WorkOrigin::Request(r) if slug_eq(r.as_str(), intake.id)
            );
        }
        j += 1;
    }
    false
}

const fn request_agrees_with_outcome(work: &WorkItem, intakes: &[&Intake]) -> bool {
    let WorkOrigin::Request(request) = work.origin else {
        return true;
    };
    let mut k = 0;
    while k < intakes.len() {
        if slug_eq(intakes[k].id, request.as_str()) {
            return match intakes[k].outcome {
                IntakeOutcome::Open => true,
                IntakeOutcome::BecameWork(target) => slug_eq(target.as_str(), work.id),
                // Перечислены без `_`: новый исход обязан решить, сходится ли он с работой.
                IntakeOutcome::DecidedBy(_)
                | IntakeOutcome::Answered { .. }
                | IntakeOutcome::Noted { .. }
                | IntakeOutcome::Rejected { .. } => false,
            };
        }
        k += 1;
    }
    false
}

#[cfg(test)]
#[path = "intake_tests.rs"]
mod tests;
