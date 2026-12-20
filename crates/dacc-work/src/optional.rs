//! Необязательные поля записей слоя работы (ADR-2026-076, форма записей).
//!
//! У каждой записи слоя, кроме `rule!`, `intake!` и `guarantee!` с их закреплённым
//! порядком полей, есть структура необязательных полей. Живых поля два — `action`
//! записи `upgrade!` и `status` записи `limitation!`, остальные структуры пусты: поле
//! появляется здесь вместе с механизмом, который его читает, со значением по умолчанию,
//! и записи проектов не меняются. Прибавить поле — дописать его в объявление структуры
//! записи, например `status: LimitationStatus = LimitationStatus::Live`; макрос записи и
//! записи проектов остаются теми же, а проект пишет поле в секции после `;`:
//! `limitation!("l-x", title: …, violated: …; status: LimitationStatus::Live);`.
//!
//! Первое живое поле — `action` записи `upgrade!`: [`UpgradeAction`] говорит, требует
//! ли запись действия от проекта. Секция принимает только названные варианты и
//! каждое поле один раз; остальное не собирается.
//!
//! Неизвестное значение — не вариант перечисления (E0599):
//!
//! ```compile_fail,E0599
//! use dacc_core::NonEmptyStr;
//! dacc_work::upgrade!("u-x",
//!     from: NonEmptyStr::new("1.0.0"), to: NonEmptyStr::new("1.1.0"),
//!     subject: NonEmptyStr::new("s"), how: NonEmptyStr::new("h");
//!     action: dacc_work::UpgradeAction::Maybe);
//! ```
//!
//! Текст вместо значения перечисления — не то поле по типу (E0308):
//!
//! ```compile_fail,E0308
//! use dacc_core::NonEmptyStr;
//! dacc_work::upgrade!("u-x",
//!     from: NonEmptyStr::new("1.0.0"), to: NonEmptyStr::new("1.1.0"),
//!     subject: NonEmptyStr::new("s"), how: NonEmptyStr::new("h");
//!     action: "none");
//! ```
//!
//! Повтор поля не молчит, оставляя последнее значение (E0025):
//!
//! ```compile_fail,E0025
//! use dacc_core::NonEmptyStr;
//! dacc_work::upgrade!("u-x",
//!     from: NonEmptyStr::new("1.0.0"), to: NonEmptyStr::new("1.1.0"),
//!     subject: NonEmptyStr::new("s"), how: NonEmptyStr::new("h");
//!     action: dacc_work::UpgradeAction::None, action: dacc_work::UpgradeAction::Required);
//! ```
//!
//! Контроль: то же поле, названное один раз, собирается, и значение доходит до записи.
//!
//! ```
//! use dacc_core::NonEmptyStr;
//! dacc_work::upgrade!("u-x",
//!     from: NonEmptyStr::new("1.0.0"), to: NonEmptyStr::new("1.1.0"),
//!     subject: NonEmptyStr::new("s"), how: NonEmptyStr::new("h");
//!     action: dacc_work::UpgradeAction::None);
//! assert_eq!(UPGRADE.optional.action, dacc_work::UpgradeAction::None);
//! ```
//!
//! Второе живое поле — `status` записи `limitation!` (ADR-2026-078): жизненный
//! цикл ограничения. Живое ограничение обязано быть объявлено работой Divergence
//! (сверка — [`crate::limitations_declared`]); принятое называет причину, по
//! которой проект сознательно не собирается чинить расхождение
//! (сверка — [`crate::accepted_limitation_unclaimed`]); снятое называет работу,
//! которая его сняла, и сверяется с журналом (храповик —
//! [`crate::limitation_lifecycle`]): работа приземлена, ни одна работа Divergence
//! записи не в работе, а связь работы Defect с записью сборка не проверяет. Поле —
//! перечисление [`LimitationStatus`], и запись без секции живая, как прежде.
//!
//! Пустая причина принятого — ошибка вычисления константы (E0080):
//!
//! ```compile_fail,E0080
//! use dacc_core::NonEmptyStr;
//! use dacc_work::LimitationStatus;
//! dacc_work::limitation!("l-x", title: NonEmptyStr::new("t"), violated: NonEmptyStr::new("v");
//!     status: LimitationStatus::Accepted(NonEmptyStr::new("   ")));
//! ```
//!
//! Текст вместо статуса — не то поле по типу (E0308):
//!
//! ```compile_fail,E0308
//! use dacc_core::NonEmptyStr;
//! dacc_work::limitation!("l-x", title: NonEmptyStr::new("t"), violated: NonEmptyStr::new("v");
//!     status: "принято");
//! ```
//!
//! Повтор поля не молчит, оставляя последнее значение (E0025):
//!
//! ```compile_fail,E0025
//! use dacc_core::NonEmptyStr;
//! use dacc_work::LimitationStatus;
//! dacc_work::limitation!("l-x", title: NonEmptyStr::new("t"), violated: NonEmptyStr::new("v");
//!     status: LimitationStatus::Live, status: LimitationStatus::Accepted(NonEmptyStr::new("другая")));
//! ```
//!
//! Контроль: статус, названный один раз, собирается, и значение доходит до
//! записи; запись без секции остаётся живой, а принятая и снятая различимы.
//!
//! ```
//! use dacc_core::NonEmptyStr;
//! mod accepted {
//!     use dacc_core::NonEmptyStr;
//!     use dacc_work::LimitationStatus;
//!     dacc_work::limitation!("l-x", title: NonEmptyStr::new("t"), violated: NonEmptyStr::new("v");
//!         status: LimitationStatus::Accepted(NonEmptyStr::new("не чиним: цена выше пользы")));
//! }
//! mod plain {
//!     use dacc_core::NonEmptyStr;
//!     dacc_work::limitation!("l-y", title: NonEmptyStr::new("t"), violated: NonEmptyStr::new("v"));
//! }
//! assert_eq!(
//!     accepted::LIMITATION.optional.status,
//!     dacc_work::LimitationStatus::Accepted(NonEmptyStr::new("не чиним: цена выше пользы"))
//! );
//! assert_eq!(plain::LIMITATION.optional.status, dacc_work::LimitationStatus::Live);
//! assert_eq!(
//!     dacc_work::LimitationOptional::NONE.status,
//!     dacc_work::LimitationStatus::Live
//! );
//! ```

/// Требует ли запись `upgrade!` действия от проекта (ADR-2026-076, запись upgrade):
/// `cargo dacc upgrade` показывает обязательные записи с текстом how, а остальные
/// одной строкой, и проект при обновлении читает только то, что от него требуется.
///
/// Перечень открыт: следующий выпуск 1.x может назвать ещё один вариант, поэтому
/// код вне реестра, сопоставляющий его, держит запасную ветвь.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UpgradeAction {
    /// Проект обязан что-то сделать, иначе его сборка, калитка или ритуал
    /// сломаются. Условие может быть названо в how: записи, которую затронет только
    /// проект с определённой возможностью, это не снимает.
    Required,
    /// Проекту делать нечего: новая возможность, строже только по запросу проекта,
    /// старая форма работает, в том числе когда обновление необязательное.
    None,
    /// Умолчание: запись старой формы, у которой действие не названо. Про неё нельзя
    /// сказать, что делать нечего, поэтому `cargo dacc upgrade` показывает её как
    /// обязательную, с текстом how.
    Unmarked,
}

use crate::schema::Limitation;
use dacc_core::{NonEmptyStr, WorkRef};

/// Состояние ограничения (ADR-2026-078): живое, принятое с причиной или снятое
/// работой. У записи одно состояние из трёх: «принято и починено
/// одновременно» невыразимо в самом типе, а принятое вместе с живой работой
/// Divergence, объявляющей то же ограничение, отвергает сверка реестра
/// ([`crate::accepted_limitation_unclaimed`]); живое обязана объявить работа
/// Divergence ([`crate::limitations_declared`]), принятое и снятое — нет.
///
/// Снятое ограничение называет работу, снявшую его, и храповик свёртки журнала
/// ([`crate::limitation_lifecycle`]) судит запись по журналу. «Объявляющая работа» записи —
/// работа Divergence с её slug (её показывает `cargo dacc refs`); Defect записи не объявляет.
/// `Resolved(w)` собирается, только когда `w` — Divergence с slug записи или Defect и
/// приземлена, и ни одна объявляющая работа записи не запланирована и не начата: пока такая
/// работа в работе, запись остаётся `Live`. `Live`, у которого ни одна объявляющая работа не
/// в работе, а хотя бы одна приземлена, не собирается: его пора отметить `Resolved`. Границы:
/// приземление и происхождение `w` не доказывают достаточность её теста `RedBefore` (так
/// названо в ADR-2026-078), а у `w` с происхождением Defect поля, называющего ограничение,
/// нет, поэтому связь такой `w` с записью не проверяет никто.
///
/// Перечень открыт, как у [`UpgradeAction`]: следующий выпуск 1.x может
/// назвать ещё один вариант, поэтому код вне реестра, сопоставляющий его,
/// держит запасную ветвь.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LimitationStatus {
    /// Ограничение живо (умолчание): его обязана объявить работа Divergence.
    Live,
    /// Проект сознательно не собирается чинить расхождение; причина видна в
    /// `cargo dacc status` и `cargo dacc ls limitation`. Такое ограничение
    /// не требует работы Divergence и не держит срез.
    Accepted(NonEmptyStr),
    /// Расхождение снято работой: ссылка на запись `work!`, снявшую его.
    /// Работа обязана быть приземлена и быть Divergence с slug ограничения или
    /// Defect (привязку Defect к ограничению никто не проверяет); пока объявляющая
    /// работа Divergence в работе, запись остаётся `Live`. Сверяет храповик
    /// ([`crate::limitation_lifecycle`]).
    Resolved(WorkRef),
}

/// Класс статуса ограничения без его значения: то, что различает три формы
/// [`LimitationStatus`]. Скан читает класс из текста записи и сверяет его с тем,
/// что видит компилятор ([`limitation_status_class`]); класс, а не значение,
/// потому что причину и работу скану сравнивать нечем и незачем.
///
/// Перечень открыт, как у [`LimitationStatus`]: код вне реестра, сопоставляющий
/// класс, держит запасную ветвь.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LimitationStatusClass {
    /// Ограничение живо: [`LimitationStatus::Live`].
    Live,
    /// Ограничение принято: [`LimitationStatus::Accepted`].
    Accepted,
    /// Ограничение снято работой: [`LimitationStatus::Resolved`].
    Resolved,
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

dacc_core::optional_fields! {
    /// Необязательные поля направления.
    ThrustOptional {}
    /// Необязательные поля среза.
    SliceOptional {}
    /// Необязательные поля единицы работы.
    WorkItemOptional {}
    /// Необязательные поля обязательства.
    ObligationOptional {}
    /// Необязательные поля ограничения.
    LimitationOptional {
        /// Состояние ограничения (ADR-2026-078): живое — умолчание, ограничение
        /// обязана объявить работа Divergence; принятое — причина, по которой
        /// проект сознательно не чинит, работа не нужна и не держит срез;
        /// снятое — работа, которая его сняла: Divergence с slug записи или
        /// Defect, приземлённая, и пока объявляющая работа Divergence в работе,
        /// реестр не соберётся (храповик [`crate::limitation_lifecycle`]); живое,
        /// у которого ни одна объявляющая работа не в работе, а хотя бы одна
        /// приземлена, не соберётся тоже. Что причина верна по смыслу, что тест
        /// работы был достаточным и что работа Defect относится к этому
        /// ограничению, не проверяет никто.
        status: LimitationStatus = LimitationStatus::Live,
    }
    /// Необязательные поля инструкции повышения версии.
    UpgradeOptional {
        /// Требует ли запись действия от проекта; без секции — `Unmarked`.
        action: UpgradeAction = UpgradeAction::Unmarked,
    }
    /// Необязательные поля объявления уровня.
    ConformanceOptional {}
    /// Необязательные поля профиля допуска.
    AdmissionProfileOptional {}
    /// Необязательные поля компонента.
    ComponentOptional {}
    /// Необязательные поля сторонней зависимости.
    ThirdPartyOptional {}
}
