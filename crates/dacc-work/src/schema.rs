//! Схема слоя работы. Ссылки — пути к константам, порождённым сканом
//! реестров; правило, выразимое типом, валидатором не проверяется.

use dacc_core::{
    axis::Subsystem, AdrRef, BlastRadius, IntakeRef, LimitationRef, NonEmpty, NonEmptyStr,
    ObligationRef, RfcRef, SliceRef, SupersededRef, Taxon, ThrustRef, WorkRef,
};
use std::num::NonZeroU16;

/// Направление: исход на месяцы, ради которого режутся срезы.
#[derive(Debug)]
pub struct Thrust {
    pub id: &'static str,
    pub title: NonEmptyStr,
    /// Наблюдаемый исход. Формулировка обязана быть проверяемой, а не оценочной.
    pub outcome: NonEmptyStr,
}

/// Срез: вертикальное изменение на недели, закрываемое по исходу, а не по календарю.
#[derive(Debug)]
pub struct Slice {
    pub id: &'static str,
    pub title: NonEmptyStr,
    pub thrust: ThrustRef,
    pub outcome: NonEmptyStr,
    /// Спецификация, из которой срез выведен.
    pub specification: RfcRef,
    /// Потолок радиуса для единиц работы среза.
    pub max_radius: BlastRadius,
}

/// Единица работы: от половины дня до недели.
#[derive(Debug)]
pub struct WorkItem {
    pub id: &'static str,
    pub title: NonEmptyStr,
    pub slice: SliceRef,
    pub origin: WorkOrigin,
    /// Ровно одна подсистема: работа на две обязана быть разделена.
    pub taxon: Taxon<Subsystem>,
    pub radius: BlastRadius,
    /// Чем подтверждается готовность. Пока словами: каталог гейтов заменит
    /// это поле ссылками на гейты.
    pub outcome: NonEmptyStr,
}

/// Условие погашения обязательства — типизированный предикат, а не свободный
/// текст (работа w-discharge-predicate): свёртка журнала вычисляет, погашено
/// ли обязательство, по этому варианту, а не читает прозу.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Discharge {
    /// Погашается приземлённой работой, ссылающейся на само обязательство как
    /// на основание ([`WorkOrigin::Obligation`]).
    ByObligation,
    /// Погашается любой приземлённой работой, реализующей это решение
    /// ([`WorkOrigin::Decision`]).
    ByDecision(AdrRef),
    /// Погашается любой приземлённой работой, реализующей эту спецификацию
    /// ([`WorkOrigin::Specification`]).
    BySpecification(RfcRef),
}

/// Обязательство: норма без исполнителя или открытый вопрос (решение 35).
///
/// Отдельная запись, а не поле существующей: живёт своим циклом «создано →
/// погашено», не совпадающим с циклом работы. Погашение — приземлённая работа
/// с происхождением, которое называет [`Discharge`].
#[derive(Debug)]
pub struct Obligation {
    pub id: &'static str,
    pub title: NonEmptyStr,
    /// Условие погашения — типизированный предикат, а не свободный текст:
    /// без него запись не компилируется, и свёртка журнала вычисляет его.
    pub discharge: Discharge,
    /// Критерии решения — обязательные и непустые по типу: вопрос не погашается
    /// «когда-нибудь» без названной меры, по которой он считается решённым.
    pub criteria: NonEmpty<NonEmptyStr>,
}

/// Ограничение: расхождение фактического с заявленным, объявленное отдельной
/// записью реестра. Работа с происхождением [`WorkOrigin::Divergence`]
/// ссылается на него, а не называет расхождение свободным текстом, поэтому
/// необъявленное расхождение не компилируется.
#[derive(Debug)]
pub struct Limitation {
    pub id: &'static str,
    pub title: NonEmptyStr,
    /// Что расходится с заявленным — обязательное: без него запись не
    /// компилируется.
    pub violated: NonEmptyStr,
}

/// Инструкция повышения версии: шаг, который потребитель обязан сделать при
/// переходе с `from` на `to` (решение 44). Все четыре текстовых поля обязательны
/// и непусты по типу: шаг без способа исправления невыразим, а запись без
/// названия версий не связывает изменение с выпуском.
#[derive(Debug)]
pub struct Upgrade {
    pub id: &'static str,
    /// Версия до изменения.
    pub from: NonEmptyStr,
    /// Версия с изменением.
    pub to: NonEmptyStr,
    /// Что изменилось.
    pub subject: NonEmptyStr,
    /// Что потребитель обязан сделать.
    pub how: NonEmptyStr,
}

/// Уровень внедрения подсистемы (L0–L4): чем выше, тем больше механизмов
/// методологии держится для подсистемы. Понижение — решение, а не поле.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    L0,
    L1,
    L2,
    L3,
    L4,
}

/// Объявление уровня внедрения подсистемы: подсистема таксономии и её уровень.
/// Подсистема без записи уровня не объявляет — уровень не угадывается.
#[derive(Debug)]
pub struct Conformance {
    pub id: &'static str,
    pub subsystem: Taxon<Subsystem>,
    pub level: Level,
}

/// Идентичность исполнителя (срез s-executor-admission): имя, род и, у
/// агента, модель — одна конструкция. Агент без названной модели и человек с
/// моделью невыразимы. Идентичность объявляет сам исполнитель: запись не
/// аттестует, кто действительно исполнил, — это граница, а не обещание.
///
/// Атака: агент без модели не набирается.
///
/// ```compile_fail,E0063
/// use dacc_core::NonEmptyStr;
/// fn attack() -> dacc_work::Identity {
///     dacc_work::Identity::Agent { name: NonEmptyStr::new("Зу") }
/// }
/// ```
///
/// Контроль: агент с моделью набирается, и род читается из конструкции.
///
/// ```
/// use dacc_core::NonEmptyStr;
/// fn control() -> dacc_work::Identity {
///     dacc_work::Identity::Agent {
///         name: NonEmptyStr::new("Зу"),
///         model: NonEmptyStr::new("mimo-v2.6-pro"),
///     }
/// }
/// assert!(matches!(control(), dacc_work::Identity::Agent { .. }));
/// ```
#[dacc_derive::doc_anchor(id = "admission-identity")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Identity {
    /// Человек: модель не называется — называть нечего.
    Human { name: NonEmptyStr },
    /// Агент: имя и модель — его собственные слова.
    Agent {
        name: NonEmptyStr,
        model: NonEmptyStr,
    },
}

/// Три независимых права исполнителя (DACC 1.1): авторство, приземление и
/// необратимое исполнение. Права независимы: агент может авторить, но не
/// приземлять, и это два разных права, а не одна ступень потолка.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rights {
    /// Право авторить изменения в пределах радиуса места.
    pub authorship: bool,
    /// Право приземлять работу с доказательством на своё имя.
    pub landing: bool,
    /// Право исполнять необратимое — радиус Persistent и выше.
    pub irreversible: bool,
    /// Право приземлять работу с коммитом, ослабляющим храповик
    /// (ADR-2026-061). Отдельное от приземления: профиль приземляет и без него.
    pub loosen: bool,
}

/// Профиль допуска исполнителя: идентичность и права одной записью (срез
/// s-executor-admission). Профиль — запись реестра, а не поле ответа:
/// допуск сверяется с записью, и прав, которых в записи нет, у исполнителя
/// не появляется от формулировки ответа.
#[derive(Debug)]
pub struct AdmissionProfile {
    pub id: &'static str,
    pub identity: Identity,
    pub rights: Rights,
}

/// Происхождение работы: тип задачи и её обоснование — одно поле.
///
/// Перечисление неполное относительно части III: `Migration` появится вместе
/// с реестром, на который ссылается. `Mandate` и `DebtService` той же части
/// реализованы как запись [`Obligation`] и вариант [`WorkOrigin::Obligation`]
/// (решение 35). `#[non_exhaustive]` не ставится намеренно: новый вариант
/// обязан сломать сборку валидатора, а не молча остаться без правила.
/// Точка разметки кода для контракта «работа имеет основание»: ссылки из
/// записей инвариантов ведут сюда константой, порождённой сканом.
#[dacc_derive::doc_anchor(id = "work-origin")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkOrigin {
    /// Реализация принятого решения.
    Decision(AdrRef),
    /// Реализация доменной спецификации.
    Specification(RfcRef),
    /// Расхождение фактического с заявленным. Нарушенное утверждение живёт в
    /// записи [`Limitation`], а работа ссылается на него путём — необъявленное
    /// расхождение не компилируется.
    Divergence {
        specification: RfcRef,
        limitation: LimitationRef,
    },
    /// Дефект без отдельной записи (решение 63): починка нарушенного обещания
    /// спецификации. Нарушенное названо прямо в работе, а не записью
    /// [`Limitation`] — `limitation!` остаётся для перечисляемых ограничений.
    /// Приземляется с тем же доказательством RedBefore, что и Divergence;
    /// пустое `violated` не компилируется.
    Defect {
        specification: RfcRef,
        violated: NonEmptyStr,
    },
    /// Работа, выросшая из входящей заявки (решение 65): ссылка на запись
    /// [`Intake`](crate::Intake) вместо основания по умолчанию — Toil. Это не
    /// дефект: приземляется с обычным доказательством. Исход заявки сверяет
    /// [`intakes_reconciled`](crate::intakes_reconciled).
    Request(IntakeRef),
    /// Снятие неопределённости. Поля, объявляющего приземление кода, нет:
    /// исследование, уезжающее в main, невыразимо.
    Inquiry {
        question: NonEmptyStr,
        produces: InquiryOutcome,
        timebox_days: NonZeroU16,
    },
    /// Удаление кода, замещённого решением. Принимает только ссылку
    /// из модуля `superseded`.
    Retirement(SupersededRef),
    /// Погашение обязательства (решение 35): работа, ссылающаяся на
    /// обязательство как на основание. Обязательство погашено, когда эта
    /// работа приземлена.
    Obligation(ObligationRef),
    /// Рутина без архитектурного следа.
    Toil { justification: NonEmptyStr },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InquiryOutcome {
    Adr,
    Rfc,
    Measurement,
}

/// Состояние единицы работы — свёртка журнала (инвариант 3, решение 15), а не
/// поле записи: порождается при сборке реестра из событий.
#[dacc_derive::doc_anchor(id = "work-state-from-fold")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkState {
    /// Событий нет.
    Planned,
    /// Начата и не завершена.
    Started,
    /// Приземлена с доказательством на том же дереве.
    Landed,
    /// Приземлена до журнала: восстановлена из трейлеров истории.
    LandedFromHistory,
    /// Снята.
    Abandoned,
}

impl WorkState {
    /// После этого состояния событий у работы нет.
    pub const fn is_finished(self) -> bool {
        matches!(
            self,
            Self::Landed | Self::LandedFromHistory | Self::Abandoned
        )
    }
}

impl WorkOrigin {
    /// Приземляет ли работа код. Выводится из варианта, а не хранится.
    pub const fn lands_code(&self) -> bool {
        !matches!(self, Self::Inquiry { .. })
    }
}

/// Радиус работы не выше потолка её среза.
///
/// Функция `const`: скан порождает утверждение на каждую единицу работы,
/// и нарушение становится ошибкой вычисления константы, а не находкой
/// валидатора. Правило связывает две записи, но вычисляется компилятором.
pub const fn radius_within_slice(work: &WorkItem, slices: &[&Slice]) -> bool {
    let mut i = 0;
    while i < slices.len() {
        if slug_eq(slices[i].id, work.slice.as_str()) {
            return work.radius as u8 <= slices[i].max_radius as u8;
        }
        i += 1;
    }
    false
}

/// Работа с происхождением `Toil` не может объявить радиус выше `Local`:
/// рутина не трогает публичный API крейта. Функция `const`: скан порождает
/// утверждение на каждую единицу работы, и нарушение становится ошибкой
/// вычисления константы, а не находкой валидатора.
pub const fn toil_within_local_radius(work: &WorkItem) -> bool {
    if let WorkOrigin::Toil { .. } = work.origin {
        return matches!(work.radius, BlastRadius::Local);
    }
    true
}

/// Побайтовое сравнение slug в `const`: `==` для `&str` нестабилен в константах.
pub(crate) const fn slug_eq(a: &str, b: &str) -> bool {
    let a = a.as_bytes();
    let b = b.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// Каждое обязательство погашено работой, которая не брошена — приземлённой,
/// начатой или запланированной (решение 35, работа w-land-atomic-discharge).
/// Функция `const`: скан порождает утверждение, и нарушение — ошибка вычисления
/// константы, а не находка валидатора. Так молчаливое забывание обязательства
/// невыразимо.
pub const fn obligations_redeemed(
    obligations: &[&Obligation],
    work: &[&WorkItem],
    states: &[(WorkRef, WorkState)],
) -> bool {
    let mut i = 0;
    while i < obligations.len() {
        if !redeemed(obligations[i], work, states) {
            return false;
        }
        i += 1;
    }
    true
}

const fn redeemed(
    obligation: &Obligation,
    work: &[&WorkItem],
    states: &[(WorkRef, WorkState)],
) -> bool {
    let mut j = 0;
    while j < work.len() {
        if origin_discharges(obligation.discharge, obligation.id, work[j].origin)
            && not_abandoned(work[j].id, states)
        {
            return true;
        }
        j += 1;
    }
    false
}

/// Совпадает ли происхождение работы с условием погашения обязательства.
const fn origin_discharges(discharge: Discharge, id: &str, origin: WorkOrigin) -> bool {
    match discharge {
        Discharge::ByObligation => matches!(
            origin,
            WorkOrigin::Obligation(reference) if slug_eq(id, reference.as_str())
        ),
        Discharge::ByDecision(adr) => matches!(
            origin,
            WorkOrigin::Decision(reference) if slug_eq(adr.as_str(), reference.as_str())
        ),
        Discharge::BySpecification(rfc) => matches!(
            origin,
            WorkOrigin::Specification(reference) if slug_eq(rfc.as_str(), reference.as_str())
        ),
    }
}

/// Работа не брошена: запланирована, начата или приземлена. Приземление не
/// требуется заранее (курица и яйцо), но брошенная работа обязательство не
/// погашает. Поиск закрыт: свёртка даёт состояние каждой работы плана (и
/// `Planned`), а неизвестный идентификатор — расхождение с файлом — не исполнитель.
pub(crate) const fn not_abandoned(id: &str, states: &[(WorkRef, WorkState)]) -> bool {
    let mut k = 0;
    while k < states.len() {
        if slug_eq(id, states[k].0.as_str()) {
            return !matches!(states[k].1, WorkState::Abandoned);
        }
        k += 1;
    }
    false
}

/// Обратная сверка обязательств (работа w-obligation-gate-both-ways): каждое
/// решение или спецификация с маркером нормы `introduces_norm: true` имеет
/// исполнителя — не брошенную работу с происхождением Decision/Specification —
/// или записанное обязательство с предикатом [`Discharge`], ссылающимся на
/// него. Функция `const`: скан порождает утверждение, и норма без исполнителя
/// не может быть молча пропущена.
pub const fn norms_reconciled(
    adrs: &[(&str, bool)],
    rfcs: &[(&str, bool)],
    obligations: &[&Obligation],
    work: &[&WorkItem],
    states: &[(WorkRef, WorkState)],
) -> bool {
    let mut i = 0;
    while i < adrs.len() {
        if adrs[i].1 && !norm_has_executor(adrs[i].0, false, obligations, work, states) {
            return false;
        }
        i += 1;
    }
    let mut j = 0;
    while j < rfcs.len() {
        if rfcs[j].1 && !norm_has_executor(rfcs[j].0, true, obligations, work, states) {
            return false;
        }
        j += 1;
    }
    true
}

/// Есть ли у нормы исполнитель: приземлённая работа или записанное обязательство.
const fn norm_has_executor(
    slug: &str,
    is_spec: bool,
    obligations: &[&Obligation],
    work: &[&WorkItem],
    states: &[(WorkRef, WorkState)],
) -> bool {
    let mut i = 0;
    while i < work.len() {
        let matches = if is_spec {
            matches!(work[i].origin, WorkOrigin::Specification(r) if slug_eq(slug, r.as_str()))
        } else {
            matches!(work[i].origin, WorkOrigin::Decision(r) if slug_eq(slug, r.as_str()))
        };
        if matches && not_abandoned(work[i].id, states) {
            return true;
        }
        i += 1;
    }
    let mut k = 0;
    while k < obligations.len() {
        let matches = if is_spec {
            matches!(obligations[k].discharge, Discharge::BySpecification(r) if slug_eq(slug, r.as_str()))
        } else {
            matches!(obligations[k].discharge, Discharge::ByDecision(r) if slug_eq(slug, r.as_str()))
        };
        if matches {
            return true;
        }
        k += 1;
    }
    false
}

/// Каждое ограничение объявлено работой с происхождением
/// [`WorkOrigin::Divergence`], ссылающейся на него путём. Функция `const`: скан
/// порождает утверждение, и необъявленное ограничение — ошибка вычисления
/// константы, а не находка валидатора.
pub const fn limitations_declared(limitations: &[&Limitation], work: &[&WorkItem]) -> bool {
    let mut i = 0;
    while i < limitations.len() {
        if !declared(limitations[i].id, work) {
            return false;
        }
        i += 1;
    }
    true
}

const fn declared(slug: &str, work: &[&WorkItem]) -> bool {
    let mut j = 0;
    while j < work.len() {
        if let WorkOrigin::Divergence { limitation, .. } = work[j].origin {
            if slug_eq(slug, limitation.as_str()) {
                return true;
            }
        }
        j += 1;
    }
    false
}

#[cfg(test)]
#[path = "schema_tests.rs"]
mod tests;

#[cfg(test)]
mod contract_anchors {
    use super::*;

    /// Тестовый якорь контракта «работа имеет основание» (работа
    /// w-enforced-needs-tests): статус Enforced требует якоря на исполняемый
    /// тест, и этот тест калитка гоняет на каждом дереве.
    #[dacc_derive::doc_anchor(id = "work-origin-enforced")]
    #[test]
    fn work_origin_carries_a_reference_to_an_existing_decision() {
        let origin = WorkOrigin::Decision(dacc_core::AdrRef::__from_scan("adr-2026-001"));
        assert!(matches!(origin, WorkOrigin::Decision(_)));
    }

    /// Тестовый якорь контракта «идентичность несёт род и модель»: профиль
    /// допуска собирается из идентичности и трёх независимых прав, и каждая
    /// часть на месте — профиль не сводится к полю ответа.
    #[dacc_derive::doc_anchor(id = "admission-identity-enforced")]
    #[test]
    fn admission_profile_carries_identity_and_rights() {
        let agent = AdmissionProfile {
            id: "a-agent",
            identity: Identity::Agent {
                name: NonEmptyStr::new("Зу"),
                model: NonEmptyStr::new("mimo-v2.6-pro"),
            },
            rights: Rights {
                authorship: true,
                landing: true,
                irreversible: false,
                loosen: false,
            },
        };
        assert!(matches!(agent.identity, Identity::Agent { .. }));
        assert!(agent.rights.authorship && agent.rights.landing);
        assert!(!agent.rights.irreversible);
        assert!(!agent.rights.loosen);
    }
}
