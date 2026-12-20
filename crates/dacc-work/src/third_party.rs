//! Запись сторонней прямой зависимости (ADR-2026-082, работа
//! w-component-direct-deps): пакет crates.io (или git, или путь вне
//! пространства), с колонками стандарта (работа w-component-columns): в
//! продукте, поверхность атаки, функции безопасности, обоснование. Полноту и
//! «в продукте» судит скан реестра: прямая зависимость снимка `workspace.tsv`
//! без записи и значение `in_product`, не совпавшее со снимком, — ошибка сборки
//! реестра с именем пакета.

use crate::optional::ThirdPartyOptional;
use dacc_core::NonEmptyStr;

/// Оценка колонки стандарта: да, косвенно или нет. Одно перечисление на три
/// колонки записи — в продукте, поверхность атаки, функции безопасности. Скан и
/// команды читают имя варианта из текста записи (`Rating::Indirect`) и своего
/// списка оценок не ведут. Поэтому тип-тень `mod Rating` с константой в файле записи дал бы
/// компилятору одно значение, а скану другое: это обход с умыслом, ему не мешает ни разбор, ни
/// сверка. Небрежные формы (голый `Yes`, псевдоним, константа) скан при снимке рабочего
/// пространства у `in_product` отклоняет, а `show` у любой колонки называет `unreadable`.
///
/// Перечень открыт, как у [`crate::UpgradeAction`]: код вне реестра, сопоставляющий
/// оценку, держит запасную ветвь.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Rating {
    /// Да.
    Yes,
    /// Косвенно.
    Indirect,
    /// Нет.
    No,
}

/// Сторонняя прямая зависимость: что даёт пакет, как он называется в
/// `Cargo.lock` и оценки стандарта. Запись не знает, какой член зависит от
/// пакета: это знает снимок рабочего пространства.
#[derive(Debug)]
pub struct ThirdParty {
    pub id: &'static str,
    /// Что даёт пакет, одной фразой.
    pub title: NonEmptyStr,
    /// Имя пакета, как в `Cargo.lock`.
    pub package: NonEmptyStr,
    /// Входит ли пакет в продукт: `Yes` — normal-зависимость публикуемого члена,
    /// `Indirect` — только build у публикуемого, `No` — иначе. Значение вычисляет
    /// скан по снимку; запись должна с ним совпасть.
    pub in_product: Rating,
    /// Поверхность атаки, которую пакет открывает продукту.
    pub attack_surface: Rating,
    /// Функции безопасности, которые продукт поручает пакету.
    pub security_function: Rating,
    /// Почему оценки такие, а пакет нужен.
    pub rationale: NonEmptyStr,
    /// Необязательные поля: умолчание, пока запись не пишет секцию после `;`.
    pub optional: ThirdPartyOptional,
}

/// Регистрация сторонней зависимости. Файл обязан называться по
/// slug-идентификатору (`tp-chrono.rs`), а slug — первый аргумент. Поля
/// `title`, `package`, `in_product`, `attack_surface`, `security_function` и
/// `rationale` обязательны: зависимость без названия пакета, оценки или
/// обоснования невыразима. Необязательные поля, когда они появятся, пишутся
/// после `;`.
#[macro_export]
macro_rules! third_party {
    ($id:literal, $($field:ident : $value:expr),* $(,)? $(; $($opt:ident : $optv:expr),* $(,)?)?) => {
        /// Запись сторонней зависимости этого файла.
        pub static THIRD_PARTY: $crate::ThirdParty = $crate::ThirdParty {
            id: $id,
            $($field: $value,)*
            optional: $crate::__optional_section!($crate::ThirdPartyOptional; $($($opt: $optv),*)?),
        };
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Запись несёт имя пакета, объяснение, три оценки и обоснование.
    #[test]
    fn a_third_party_record_carries_its_package_and_columns() {
        let record = ThirdParty {
            id: "tp-chrono",
            title: NonEmptyStr::new("Dates and times"),
            package: NonEmptyStr::new("chrono"),
            in_product: Rating::Yes,
            attack_surface: Rating::No,
            security_function: Rating::Indirect,
            rationale: NonEmptyStr::new("Parses dates"),
            optional: ThirdPartyOptional::NONE,
        };
        assert_eq!(record.package.as_str(), "chrono");
        assert_eq!(record.title.as_str(), "Dates and times");
        assert_eq!(record.in_product, Rating::Yes);
        assert_eq!(record.attack_surface, Rating::No);
        assert_eq!(record.security_function, Rating::Indirect);
        assert_eq!(record.rationale.as_str(), "Parses dates");
    }
}
