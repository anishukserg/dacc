//! Схема решения. Правила, которые в обычной методологии проверялись бы
//! валидатором, здесь выражены типами и потому не проверяются вовсе.
//! Атаки на эти правила и их контроли — [`crate::attacks`].

use crate::commit_sha::CommitSha;
use crate::optional::{
    ArchitectureDecisionOptional, DomainSpecificationOptional, InvariantOptional, ReviewOptional,
};
use chrono::NaiveDate;
use dacc_core::{
    axis::Subsystem, AdmissionRef, AdrRef, AnchorId, Channel, NonEmpty, NonEmptyStr, RfcRef, Taxon,
    WorkRef,
};

/// Статус документа.
///
/// `SupersededBy` несёт ссылку на замещающее решение: замещение без указания,
/// чем именно замещено, невыразимо.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocStatus {
    Draft,
    Active,
    Deprecated,
    SupersededBy(AdrRef),
}

impl DocStatus {
    /// Имя статуса в выводе: `draft`, `active`, `deprecated`, `superseded`.
    ///
    /// Замещающее решение `SupersededBy` в имя не входит.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Deprecated => "deprecated",
            Self::SupersededBy(_) => "superseded",
        }
    }
}

/// Ломающее изменение и инструкции миграции — одна конструкция.
///
/// Приём из решения 4: прежде здесь была пара полей
/// `breaking: bool` + `migration_notes: &[&str]`, согласованность которых
/// приходилось сверять валидатором. Теперь инструкции живут **внутри**
/// варианта `Yes` и непусты по типу, поэтому отметить изменение ломающим
/// и не приложить инструкции нельзя синтаксически. Каждый шаг тоже непуст:
/// список пустых строк формально непуст, но ничего не предписывает.
#[dacc_derive::doc_anchor(id = "breaking-migration")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Breaking {
    No,
    Yes { migration: NonEmpty<NonEmptyStr> },
}

impl Breaking {
    #[must_use]
    pub const fn is_breaking(&self) -> bool {
        matches!(self, Self::Yes { .. })
    }
}

#[derive(Debug)]
pub struct ArchitectureDecision {
    pub title: &'static str,
    pub status: DocStatus,
    /// Только значения оси подсистем: значение другой оси — ошибка типа.
    pub subsystems: &'static [Taxon<Subsystem>],
    /// Канал публикации документа (решение 21): публикуется только документ
    /// своего канала; ссылка через границу канала — отказ экспорта.
    pub channel: Channel,
    pub context: &'static str,
    pub decision: &'static str,
    pub trade_offs: &'static [&'static str],
    pub constraints: &'static [&'static str],
    /// Непусто по типу, и каждое имя непусто: запись без авторов невыразима.
    pub authors: NonEmpty<NonEmptyStr>,
    pub decided_at: NaiveDate,
    pub breaking: Breaking,
    /// Объявляет ли решение норму — связывающее обещание, требующее
    /// исполнителя: приземлённой работы с происхождением Decision или
    /// записанного обязательства (работа w-obligation-gate-both-ways).
    pub introduces_norm: bool,
    /// Ссылки на разметку кода. Каждая — путь к константе, порождённой
    /// сканом исходников: удалили разметку, ссылка не собирается.
    pub code_refs: &'static [AnchorId],
    pub related_rfcs: &'static [RfcRef],
    /// Необязательные поля: умолчание, пока запись не пишет секцию после `;`.
    pub optional: ArchitectureDecisionOptional,
}

#[cfg(test)]
mod tests {
    use super::*;
    use dacc_core::nonempty_str;

    #[test]
    fn breaking_carries_its_migration() {
        let b = Breaking::Yes {
            migration: nonempty_str!["перекодировать страницы"],
        };
        assert!(b.is_breaking());
        assert_eq!(
            b,
            Breaking::Yes {
                migration: nonempty_str!["перекодировать страницы"]
            }
        );
    }

    #[test]
    fn superseded_names_its_successor() {
        let s = DocStatus::SupersededBy(AdrRef::__from_scan("adr-2026-007"));
        assert!(matches!(s, DocStatus::SupersededBy(r) if r.as_str() == "adr-2026-007"));
    }

    /// Имя статуса — часть вывода всех форматов и обещание внешнему коду:
    /// каждый вариант назван, замещение — `superseded` без замещающего.
    #[test]
    fn every_status_has_its_name() {
        let successor = AdrRef::__from_scan("adr-2026-007");
        for (status, name) in [
            (DocStatus::Draft, "draft"),
            (DocStatus::Active, "active"),
            (DocStatus::Deprecated, "deprecated"),
            (DocStatus::SupersededBy(successor), "superseded"),
        ] {
            assert_eq!(status.name(), name);
        }
    }
}

/// Доменная спецификация: что требуется, в отличие от решения — как сделано.
///
/// Отвечает на вопрос «чего мы хотим», решение — на вопрос «как решили».
/// Работа выводится либо из спецификации, либо из решения.
#[derive(Debug)]
pub struct DomainSpecification {
    pub title: &'static str,
    pub status: DocStatus,
    pub target: &'static [Taxon<Subsystem>],
    /// Канал публикации спецификации (решение 21).
    pub channel: Channel,
    /// Наблюдаемый результат. Формулировка обязана быть проверяемой
    /// инструментом, а не оценочной.
    pub goal: &'static str,
    pub input_contract: &'static str,
    pub output_contract: &'static str,
    /// Утверждения, которые обязаны держаться. Непусто по типу: спецификация
    /// без единого инварианта ничего не требует.
    pub invariants: NonEmpty<NonEmptyStr>,
    pub authors: NonEmpty<NonEmptyStr>,
    pub decided_at: NaiveDate,
    /// Решения, реализующие эту спецификацию.
    pub decided_by: &'static [AdrRef],
    /// Объявляет ли спецификация норму — связывающее обещание, требующее
    /// исполнителя: приземлённой работы с происхождением Specification или
    /// записанного обязательства (работа w-obligation-gate-both-ways).
    pub introduces_norm: bool,
    /// Необязательные поля: умолчание, пока запись не пишет секцию после `;`.
    pub optional: DomainSpecificationOptional,
}

/// Инвариант: гарантия, которая обязана держаться (решение 45). Статус —
/// вариант, а не строка: запись не может сказать «Enforced», не сказав, как
/// нарушение было проведено.
#[derive(Debug)]
pub struct Invariant {
    pub id: &'static str,
    /// Спецификация, чей контракт держит инвариант (работа
    /// w-invariant-spec-link): запись обязана назвать свою спецификацию, и
    /// запись без неё не компилируется.
    pub specification: RfcRef,
    /// Как далеко инвариант доведён.
    pub status: InvariantStatus,
    /// Что обязано держаться.
    pub statement: NonEmptyStr,
    /// Почему обязано держаться и как выглядит нарушение.
    pub rationale: &'static str,
    /// Разметка кода, где инвариант держится.
    pub enforced_by: &'static [AnchorId],
    /// Разметка тестов, которые его доказывают. Пусто допустимо у `Planned` и
    /// `Enforced::Unrepresentable`; у `Claimed` пустой список отвергает
    /// [`Invariant::checked`] при вычислении константы.
    pub tests: &'static [AnchorId],
    /// Необязательные поля: умолчание, пока запись не пишет секцию после `;`.
    pub optional: InvariantOptional,
}

impl Invariant {
    /// Проверка записи в `const`: `Claimed` говорит «код и тесты есть», и
    /// без единого теста запись не собирается (E0080). `Adversarial` непуст
    /// по типу, `Planned` и `Unrepresentable` тестов не требуют.
    ///
    /// # Panics
    ///
    /// Паникует у записи `Claimed` без единого теста.
    #[must_use]
    pub const fn checked(self) -> Self {
        assert!(
            !(matches!(self.status, InvariantStatus::Claimed { .. }) && self.tests.is_empty()),
            "dacc: инвариант Claimed без единого теста"
        );
        self
    }
}

/// Как далеко доведён инвариант (решение 45).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum InvariantStatus {
    /// Решено, не построено: кода, тестов и обхода нет.
    Planned,
    /// Код и тесты есть; обход описан, но не опробован.
    Claimed { bypass: NonEmptyStr },
    /// Код, тесты и попытка обхода существуют.
    Enforced(Enforced),
}

/// Проверенный инвариант: нарушение невыразимо или обход опробован тестами.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Enforced {
    /// Типы делают нарушение невыразимым.
    Unrepresentable,
    /// Описанный обход опробован атакующими тестами. Тесты непусты по типу:
    /// «опробован» без единой атаки невыразимо.
    Adversarial {
        bypass: NonEmptyStr,
        tests: NonEmpty<AnchorId>,
    },
}

/// Независимое чтение (решение 46) работы (решение 66): угол, находки и их
/// судьба, проверенная работа и проверяющий.
///
/// `work` и `reviewer` — типизированные ссылки: проверка несуществующей работы
/// или неизвестным профилем не собирается. Приземление работы берёт проверку
/// из таблицы `REVIEW_LINKS`, которую порождает скан (см. [`ReviewLink`]).
#[derive(Debug)]
pub struct Review {
    pub id: &'static str,
    /// Что прочитано.
    pub title: NonEmptyStr,
    /// Угол, под которым читали, — граница чтения на записи.
    pub angle: NonEmptyStr,
    /// Проверенная работа.
    pub work: WorkRef,
    /// Кто проверял: профиль допуска или посторонний. Независимость решают
    /// профили, а не свободный текст `authors`.
    pub reviewer: Reviewer,
    /// Что проверено: коммит, который читал проверяющий, или ничего не названо.
    pub reviewed: Reviewed,
    /// Каждая находка и её состояние. Пустой список — чистая проверка.
    pub findings: &'static [Finding],
    /// Кто читал; для вердикта — читатель, не пишущий других записей.
    pub authors: NonEmpty<NonEmptyStr>,
    /// Когда чтение состоялось.
    pub decided_at: NaiveDate,
    /// Необязательные поля: умолчание, пока запись не пишет секцию после `;`.
    pub optional: ReviewOptional,
}

impl Review {
    /// Есть ли находка в состоянии «открыта»: открытая находка — отказ
    /// приземления (решение 66).
    #[must_use]
    pub const fn has_open_findings(&self) -> bool {
        let mut rest = self.findings;
        while let [finding, tail @ ..] = rest {
            if matches!(finding.state, FindingState::Open) {
                return true;
            }
            rest = tail;
        }
        false
    }
}

/// Проверяющий. Запись не приписывает проверку профилю, которым проверяющий
/// не был: чтение стороннего человека или агента вне реестра допуска —
/// `Outside`, и честная история сохраняется.
///
/// Посторонний не имеет профиля допуска, поэтому приземление (`REVIEW_LINKS`
/// несёт для него `reviewer: None`) его проверкой независимость не засчитывает:
/// сравнивать его с автором и приземляющим нечем.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Reviewer {
    /// Проверял исполнитель с профилем допуска.
    Profile(AdmissionRef),
    /// Проверял тот, у кого профиля допуска нет.
    Outside { name: NonEmptyStr },
}

impl Reviewer {
    /// Профиль проверяющего; у постороннего его нет.
    #[must_use]
    pub const fn profile(&self) -> Option<AdmissionRef> {
        match self {
            Reviewer::Profile(profile) => Some(*profile),
            Reviewer::Outside { .. } => None,
        }
    }
}

/// Что проверено (ADR-2026-066, работа w-review-binds-tree). Приземление
/// засчитывает проверку, только если приземляемое дерево — дерево названного
/// коммита, с точностью до записей проверок, журнала и порождённых файлов.
/// Проверка, написанная к раннему состоянию работы, после переписанного кода
/// не засчитывается.
///
/// Прочитанное не вычисляется из записи: проверяющий называет коммит, как
/// называет себя профилем. Приземление сравнивает деревья, а не доверяет
/// названию.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Reviewed {
    /// Проверяющий читал этот коммит.
    Commit(CommitSha),
    /// Запись не называет коммита: чтение не о дереве этого репозитория или
    /// написано до того, как проверка стала привязываться к дереву. Приземление
    /// такую проверку не засчитывает; находки её по-прежнему учитываются.
    Unbound,
}

impl Reviewed {
    /// Названный коммит; `None` у непривязанной проверки.
    #[must_use]
    pub const fn commit(&self) -> Option<CommitSha> {
        match self {
            Reviewed::Commit(sha) => Some(*sha),
            Reviewed::Unbound => None,
        }
    }
}

/// Находка проверки: текст и состояние.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finding {
    pub text: NonEmptyStr,
    pub state: FindingState,
}

/// Состояние находки. «Решена» несёт пояснение — как именно: решённая находка
/// без пояснения невыразима.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FindingState {
    Open,
    Resolved { note: NonEmptyStr },
}

/// Строка таблицы связей проверок: то, что приземлению нужно знать о записи
/// `review!`, без текстов. Скан порождает `REVIEW_LINKS` — по строке на запись.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReviewLink {
    pub work: WorkRef,
    /// Профиль проверяющего; `None` у постороннего — независимость такая
    /// проверка не засчитывает.
    pub reviewer: Option<AdmissionRef>,
    /// Коммит, который читал проверяющий; `None` у непривязанной проверки.
    pub reviewed: Option<CommitSha>,
    pub has_open_findings: bool,
}

impl ReviewLink {
    /// Строка таблицы для записи; `const`, потому что таблица — `static`.
    #[must_use]
    pub const fn of(review: &Review) -> Self {
        Self {
            work: review.work,
            reviewer: review.reviewer.profile(),
            reviewed: review.reviewed.commit(),
            has_open_findings: review.has_open_findings(),
        }
    }
}

/// Гарантия: обещание, атакующий тест и позитивный контроль одной записью
/// (решение 41). Ссылки — пути к константам разметки: гарантия без
/// существующей атаки или без контроля не компилируется, поэтому висячее
/// обещание и осиротевшая атака невыразимы.
///
/// Атака и контроль — разные разметки: контроль, равный атаке, ничего не
/// контролирует. Поля закрыты, единственный путь к записи —
/// [`Guarantee::new`], и совпадение ссылок отвергается при вычислении
/// константы (E0080).
#[derive(Debug)]
pub struct Guarantee {
    id: &'static str,
    promise: NonEmptyStr,
    attack: AnchorId,
    control: AnchorId,
}

impl Guarantee {
    /// Запись гарантии. Совпадение `attack` и `control` — паника, а в `static`
    /// или `const` — ошибка компиляции.
    ///
    /// # Panics
    ///
    /// Паникует, если `attack` и `control` — одна и та же разметка.
    #[must_use]
    pub const fn new(
        id: &'static str,
        promise: NonEmptyStr,
        attack: AnchorId,
        control: AnchorId,
    ) -> Self {
        assert!(
            !attack.same_as(control),
            "dacc: атака и контроль гарантии — одна и та же разметка"
        );
        Self {
            id,
            promise,
            attack,
            control,
        }
    }

    #[must_use]
    pub const fn id(&self) -> &'static str {
        self.id
    }

    /// Обещание — текст из GUARANTEES.md, которому служит эта запись.
    #[must_use]
    pub const fn promise(&self) -> NonEmptyStr {
        self.promise
    }

    /// Разметка атакующего compile_fail-теста.
    #[must_use]
    pub const fn attack(&self) -> AnchorId {
        self.attack
    }

    /// Разметка позитивного контроля той же формы.
    #[must_use]
    pub const fn control(&self) -> AnchorId {
        self.control
    }
}
