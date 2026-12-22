//! Предмет, вид и доказательства события журнала: типы, которые разбор полей
//! (`event_parse`) строит, а `event` собирает в событие. Вынесены из `event`,
//! чтобы разбор не зависел от события (цикл модулей). Пути
//! `dacc_journal::event::…` прежние — `event` их реэкспортирует.

use crate::proof::Proof;

/// Предмет события: единица работы, срез или обязательство, адресуемый slug.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Subject {
    /// Единица работы, slug вида `w-fix-gitignore`.
    Work(String),
    /// Срез, slug вида `s-versioning`.
    Slice(String),
    /// Обязательство (решение 35). Событий у обязательства нет: погашение —
    /// приземлённая работа, а не событие журнала. Ось нужна для свёртки.
    Obligation(String),
}

impl Subject {
    /// Идентификатор в плане: `w-fix-gitignore`, `s-versioning` или `o-fix-x`.
    #[must_use]
    pub fn id(&self) -> &str {
        match self {
            Self::Work(slug) | Self::Slice(slug) | Self::Obligation(slug) => slug,
        }
    }

    /// Разбирает `w-fix-gitignore`, `s-versioning` или `o-fix-x`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Subject> {
        match text.as_bytes() {
            [b'w', b'-', ..] => Some(Self::Work(text.to_owned())),
            [b's', b'-', ..] => Some(Self::Slice(text.to_owned())),
            [b'o', b'-', ..] => Some(Self::Obligation(text.to_owned())),
            _ => None,
        }
    }
}

/// Значение поля `commit` приземления в одном коммите с содержанием: коммит,
/// внёсший само событие (правило — в документации модуля `event`).
pub const SELF_COMMIT: &str = "self";

/// Чем подтверждено приземление.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evidence {
    /// Событием gate на том же дереве.
    Gate,
    /// Восстановлено из трейлеров истории, когда журнала ещё не было.
    History,
}

/// Вердикт калитки в событии gate (решение 22).
///
/// Журнал двуформатный: прежние события несут прозу, новые — структуру. Прозу
/// прежних событий журнал читает без правки — файл события неизменен.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateVerdict {
    /// Прозаический вердикт прежнего события (решение 19).
    Prose(String),
    /// Структурный вердикт нового события: пройденные шаги, их общее число,
    /// пропущенные, число прошедших атак и минимальный тулчейн. `msrv` есть
    /// только у полного яруса; ярус коммита минимальную версию не исполняет
    /// (решение 33), и `msrv` у него отсутствует.
    Structured {
        /// Число пройденных шагов калитки.
        passed: usize,
        /// Общее число шагов калитки.
        total: usize,
        /// Имена пропущенных шагов.
        skipped: Vec<String>,
        /// Число пройденных атак.
        attacks: usize,
        /// Минимальный тулчейн полного яруса.
        msrv: Option<String>,
    },
}

/// Вид события и его поля.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// Работа начата.
    Started {
        /// Профиль исполнителя, начавшего работу, — автор работы для проверки
        /// независимости при приземлении (w-land-independence). Прежние
        /// события его не несут.
        executor: Option<String>,
    },
    /// Калитка проверила дерево.
    Gate {
        /// Имя яруса калитки.
        gate: String,
        /// Хэш проверенного дерева.
        tree: String,
        /// Вердикт калитки.
        verdict: GateVerdict,
        /// Профиль исполнителя (тезис 4 DACC.md). Прежние события его не
        /// несут, и это не ошибка; новые пишут его всегда.
        executor: Option<String>,
    },
    /// Работа приземлена.
    Landed {
        /// Хэш коммита приземления или [`SELF_COMMIT`].
        commit: String,
        /// Хэш дерева приземления.
        tree: String,
        /// Чем подтверждено приземление.
        evidence: Evidence,
        /// Анти-вакуумные виды доказательства в порядке ключей события.
        proofs: Vec<Proof>,
        /// Профиль исполнителя, приземлившего работу; прежние события его не
        /// несут.
        executor: Option<String>,
    },
    /// Работа снята.
    Abandoned {
        /// Причина снятия.
        reason: String,
    },
    /// Срез закрыт.
    Closed,
    /// Отмена события: позиция отменяемой записи и причина (ADR-2026-057).
    Void {
        /// Позиция отменяемой записи: `journal.toml#N`.
        voids: String,
        /// Причина отмены.
        reason: String,
    },
}

impl Kind {
    /// Приземление в одном коммите с содержанием: `commit = "self"`.
    #[must_use]
    pub fn is_self_landed(&self) -> bool {
        matches!(self, Self::Landed { commit, .. } if commit == SELF_COMMIT)
    }

    /// Имя вида в файле и в имени файла.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Self::Started { .. } => "started",
            Self::Gate { .. } => "gate",
            Self::Landed { .. } => "landed",
            Self::Abandoned { .. } => "abandoned",
            Self::Closed => "closed",
            Self::Void { .. } => "void",
        }
    }
}
