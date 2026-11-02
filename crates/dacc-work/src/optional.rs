//! Необязательные поля записей слоя работы (ADR-2026-076, форма записей).
//!
//! У каждой записи слоя, кроме `rule!`, `intake!` и `guarantee!` с их закреплённым
//! порядком полей, есть структура необязательных полей. Живых полей два — `action`
//! записи `upgrade!` и `accepted` записи `limitation!`, остальные структуры пусты: поле
//! появляется здесь вместе с механизмом, который его читает, со значением по умолчанию,
//! и записи проектов не меняются. Прибавить поле — дописать его в объявление структуры
//! записи, например `accepted: Option<NonEmptyStr> = None`; макрос записи и записи
//! проектов остаются теми же, а проект пишет поле в секции после `;`:
//! `limitation!("l-x", title: …, violated: …; accepted: Some(NonEmptyStr::new("…")));`.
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
//! Второе живое поле — `accepted` записи `limitation!` (ADR-2026-077): причина, по
//! которой проект сознательно не собирается чинить расхождение. Ограничение с причиной
//! не требует работы Divergence (сверка — [`crate::accepted_limitation_unclaimed`]).
//! Поле — `Option<NonEmptyStr>`, и пустая причина не собирается, как и везде.
//!
//! Пустая причина — ошибка вычисления константы (E0080):
//!
//! ```compile_fail,E0080
//! use dacc_core::NonEmptyStr;
//! dacc_work::limitation!("l-x", title: NonEmptyStr::new("t"), violated: NonEmptyStr::new("v");
//!     accepted: Some(NonEmptyStr::new("   ")));
//! ```
//!
//! Текст вместо `Some(NonEmptyStr)` — не то поле по типу (E0308):
//!
//! ```compile_fail,E0308
//! use dacc_core::NonEmptyStr;
//! dacc_work::limitation!("l-x", title: NonEmptyStr::new("t"), violated: NonEmptyStr::new("v");
//!     accepted: "причина");
//! ```
//!
//! Повтор поля не молчит, оставляя последнее значение (E0025):
//!
//! ```compile_fail,E0025
//! use dacc_core::NonEmptyStr;
//! dacc_work::limitation!("l-x", title: NonEmptyStr::new("t"), violated: NonEmptyStr::new("v");
//!     accepted: Some(NonEmptyStr::new("одна")), accepted: Some(NonEmptyStr::new("другая")));
//! ```
//!
//! Контроль: причина, названная один раз, собирается, и значение доходит до записи;
//! запись без секции остаётся непринятой.
//!
//! ```
//! use dacc_core::NonEmptyStr;
//! mod accepted {
//!     use dacc_core::NonEmptyStr;
//!     dacc_work::limitation!("l-x", title: NonEmptyStr::new("t"), violated: NonEmptyStr::new("v");
//!         accepted: Some(NonEmptyStr::new("не чиним: цена выше пользы")));
//! }
//! mod plain {
//!     use dacc_core::NonEmptyStr;
//!     dacc_work::limitation!("l-y", title: NonEmptyStr::new("t"), violated: NonEmptyStr::new("v"));
//! }
//! assert_eq!(
//!     accepted::LIMITATION.optional.accepted.as_ref().map(NonEmptyStr::as_str),
//!     Some("не чиним: цена выше пользы")
//! );
//! assert_eq!(plain::LIMITATION.optional.accepted, None);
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

use dacc_core::NonEmptyStr;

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
        /// Причина, по которой проект сознательно не собирается чинить расхождение
        /// (ADR-2026-077): ограничение с причиной не требует работы Divergence и не
        /// держит срез, а причина вместе с такой работой не собирается. Без секции —
        /// `None`: ограничение, как прежде, обязано быть объявлено работой. Причина
        /// видна в `cargo dacc status` и `cargo dacc ls limitation`; что она верна по
        /// смыслу, не проверяет никто.
        accepted: Option<NonEmptyStr> = None,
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
}
