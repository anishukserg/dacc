//! Запись сторонней прямой зависимости (ADR-2026-082, работа
//! w-component-direct-deps): пакет crates.io (или git, или путь вне
//! пространства), от которого прямо зависит какой-либо член рабочего
//! пространства. Полноту судит скан реестра: прямая зависимость снимка
//! `workspace.tsv` без записи — ошибка сборки реестра с именем пакета.

use dacc_core::NonEmptyStr;

/// Сторонняя прямая зависимость: что даёт пакет и как он называется в
/// `Cargo.lock`. Запись не знает, какой член зависит от пакета: это знает
/// снимок рабочего пространства.
#[derive(Debug)]
pub struct ThirdParty {
    pub id: &'static str,
    /// Что даёт пакет, одной фразой.
    pub title: NonEmptyStr,
    /// Имя пакета, как в `Cargo.lock`.
    pub package: NonEmptyStr,
}

/// Регистрация сторонней зависимости. Файл обязан называться по
/// slug-идентификатору (`tp-chrono.rs`), а slug — первый аргумент. Оба поля
/// обязательны: зависимость без названия пакета или без объяснения невыразима.
#[macro_export]
macro_rules! third_party {
    ($id:literal, $($field:ident : $value:expr),* $(,)?) => {
        /// Запись сторонней зависимости этого файла.
        pub static THIRD_PARTY: $crate::ThirdParty = $crate::ThirdParty {
            id: $id,
            $($field: $value,)*
        };
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Запись несёт имя пакета и объяснение.
    #[test]
    fn a_third_party_record_carries_its_package_and_title() {
        let record = ThirdParty {
            id: "tp-chrono",
            title: NonEmptyStr::new("Dates and times"),
            package: NonEmptyStr::new("chrono"),
        };
        assert_eq!(record.package.as_str(), "chrono");
        assert_eq!(record.title.as_str(), "Dates and times");
    }
}
