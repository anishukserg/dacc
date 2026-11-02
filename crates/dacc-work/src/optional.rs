//! Необязательные поля записей слоя работы (ADR-2026-076, форма записей).
//!
//! У каждой записи слоя, кроме `rule!`, `intake!` и `guarantee!` с их закреплённым
//! порядком полей, есть структура необязательных полей. Живое поле одно — `action`
//! записи `upgrade!`, остальные структуры пусты: поле появляется здесь вместе с
//! механизмом, который его читает, со значением по умолчанию, и записи проектов
//! не меняются. Прибавить поле — дописать его в
//! объявление структуры записи, например
//! `accepted: Option<NonEmptyStr> = None`; макрос записи и записи проектов
//! остаются теми же, а проект пишет поле в секции после `;`:
//! `limitation!("l-x", title: …, violated: …; accepted: …);`.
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
    LimitationOptional {}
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
