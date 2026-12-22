//! Схема слоя работы. Ссылки — пути к константам, порождённым сканом
//! реестров; правило, выразимое типом, валидатором не проверяется.

use crate::optional::{
    AdmissionProfileOptional, ConformanceOptional, LimitationOptional, LimitationStatus,
    LimitationStatusClass, ObligationOptional, SliceOptional, ThrustOptional, UpgradeOptional,
    WorkItemOptional,
};
use dacc_core::{
    axis::Subsystem, AdrRef, BlastRadius, IntakeRef, LimitationRef, NonEmpty, NonEmptyStr,
    ObligationRef, RfcRef, SliceRef, SupersededRef, Taxon, ThrustRef,
};
use std::num::NonZeroU16;

/// Направление: исход на месяцы, ради которого режутся срезы.
#[derive(Debug)]
pub struct Thrust {
    pub id: &'static str,
    pub title: NonEmptyStr,
    /// Наблюдаемый исход. Формулировка обязана быть проверяемой, а не оценочной.
    pub outcome: NonEmptyStr,
    /// Необязательные поля: умолчание, пока запись не пишет секцию после `;`.
    pub optional: ThrustOptional,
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
    /// Необязательные поля: умолчание, пока запись не пишет секцию после `;`.
    pub optional: SliceOptional,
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
    /// Необязательные поля: умолчание, пока запись не пишет секцию после `;`.
    pub optional: WorkItemOptional,
}

/// Условие погашения обязательства — типизированный предикат, а не свободный
/// текст (работа w-discharge-predicate): свёртка журнала вычисляет, погашено
/// ли обязательство, по этому варианту, а не читает прозу.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Discharge {
    /// Погашается приземлённой работой, ссылающейся на само обязательство как
    /// на основание ([`WorkOrigin::Obligation`]).
    Obligation,
    /// Погашается любой приземлённой работой, реализующей это решение
    /// ([`WorkOrigin::Decision`]).
    Decision(AdrRef),
    /// Погашается любой приземлённой работой, реализующей эту спецификацию
    /// ([`WorkOrigin::Specification`]).
    Specification(RfcRef),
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
    /// Необязательные поля: умолчание, пока запись не пишет секцию после `;`.
    pub optional: ObligationOptional,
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
    /// Необязательные поля: умолчание, пока запись не пишет секцию после `;`.
    pub optional: LimitationOptional,
}

/// Класс статуса записи ограничения, как его видит компилятор. Функция `const`:
/// скан порождает утверждение на каждое ограничение, что класс, прочитанный из
/// текста записи, совпадает с этим (работа w-limitation-status-agreement), и
/// расхождение — тип-тень `LimitationStatus` в файле записи или иное выражение —
/// ошибка вычисления константы, называющая slug.
#[must_use]
pub const fn limitation_status_class(limitation: &Limitation) -> LimitationStatusClass {
    match limitation.optional.status {
        LimitationStatus::Live => LimitationStatusClass::Live,
        LimitationStatus::Accepted(_) => LimitationStatusClass::Accepted,
        LimitationStatus::Resolved(_) => LimitationStatusClass::Resolved,
    }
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
    /// Необязательные поля: умолчание, пока запись не пишет секцию после `;`.
    pub optional: UpgradeOptional,
}

/// Уровень внедрения подсистемы (L0–L4): чем выше, тем больше механизмов
/// методологии держится для подсистемы. Понижение — решение, а не поле.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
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
    /// Необязательные поля: умолчание, пока запись не пишет секцию после `;`.
    pub optional: ConformanceOptional,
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
#[non_exhaustive]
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
#[expect(
    clippy::struct_excessive_bools,
    reason = "API-2.0: четыре права — четыре bool в литерале `Rights {..}` записей допуска чужих реестров (форма записи заморожена, решение 76); набор прав вместо bool — перепроектирование записи, не механическая правка"
)]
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
    /// Необязательные поля: умолчание, пока запись не пишет секцию после `;`.
    pub optional: AdmissionProfileOptional,
}

/// Происхождение работы: тип задачи и её обоснование — одно поле.
///
/// Перечисление неполное относительно части III: `Migration` появится вместе
/// с реестром, на который ссылается. `Mandate` и `DebtService` той же части
/// реализованы как запись [`Obligation`] и вариант [`WorkOrigin::Obligation`]
/// (решение 35). `#[non_exhaustive]` не ставится намеренно: инструмент сам
/// разбирает перечисление исчерпывающим сопоставлением в другом крейте
/// (`dacc-access`), новый вариант обязан сломать его сборку, а не молча
/// остаться без правила, и сопровождается записью upgrade с действием
/// (ADR-2026-076).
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
    /// Приземляется с тем же доказательством `RedBefore`, что и Divergence;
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
#[non_exhaustive]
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
    /// Имя состояния в выводе: `planned`, `started`, `landed`, `abandoned`.
    ///
    /// `LandedFromHistory` называется так же, как `Landed`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::Started => "started",
            Self::Landed | Self::LandedFromHistory => "landed",
            Self::Abandoned => "abandoned",
        }
    }

    /// После этого состояния событий у работы нет.
    #[must_use]
    pub const fn is_finished(self) -> bool {
        matches!(
            self,
            Self::Landed | Self::LandedFromHistory | Self::Abandoned
        )
    }
}

impl WorkOrigin {
    /// Приземляет ли работа код. Выводится из варианта, а не хранится.
    #[must_use]
    pub const fn lands_code(&self) -> bool {
        !matches!(self, Self::Inquiry { .. })
    }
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
        let origin = WorkOrigin::Decision(AdrRef::__from_scan("adr-2026-001"));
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
            optional: AdmissionProfileOptional::NONE,
        };
        assert!(matches!(agent.identity, Identity::Agent { .. }));
        assert!(agent.rights.authorship && agent.rights.landing);
        assert!(!agent.rights.irreversible);
        assert!(!agent.rights.loosen);
    }
}
