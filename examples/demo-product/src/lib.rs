//! Рабочий код продукта. Разметка `#[doc_anchor]` связывает фрагменты
//! с решениями: удаление размеченного элемента ломает ссылку из решения.

// Нестабильные возможности запрещены и в doctest: lints манифеста на них не
// распространяются, а атаки выполняются под RUSTC_BOOTSTRAP (решение 12).
#![doc(test(attr(forbid(unstable_features))))]

// Правила о форме дерева проверяются при сборке крейта (решение 60, работа w-file-size-rule).
dacc_rules_macro::check_crate!();

// Разметка — атрибут-маркер: он проверяет свои аргументы и возвращает элемент
// без изменений. Константы ссылок порождает скан (RFC-0001), поэтому ставить
// разметку можно где угодно, включая методы внутри `impl`.
use dacc_derive::doc_anchor;

/// План выполнения запроса: упорядоченные шаги и хеш исходного текста.
#[doc_anchor(id = "plan-ir", mode = "snippet")]
#[derive(Debug)]
pub struct PlanIr {
    /// Шаги плана в порядке выполнения.
    pub steps: Vec<PlanStep>,
    /// Хеш исходного запроса, из которого построен план.
    pub source_hash: u64,
}

/// Шаг плана выполнения.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanStep {
    /// Чтение таблицы с номером `table`.
    Scan {
        /// Номер читаемой таблицы.
        table: u32,
    },
    /// Отбор строк по колонке с номером `column`.
    Filter {
        /// Номер колонки, по которой идёт отбор.
        column: u32,
    },
}

impl PlanIr {
    /// Годен ли план к выполнению: в нём есть хотя бы один шаг.
    #[doc_anchor(id = "plan-ir-nonempty", mode = "embed")]
    #[must_use]
    pub fn is_executable(&self) -> bool {
        !self.steps.is_empty()
    }
}

/// Форматы страниц данных.
pub mod page {
    use dacc_derive::doc_anchor;

    /// Заголовок страницы данных: формат версии 4.
    #[doc_anchor(id = "page-header", mode = "ref")]
    #[derive(Debug)]
    pub struct PageHeader {
        /// Версия формата страницы.
        pub version: u8,
        /// Битовые флаги страницы.
        pub flags: u16,
        /// Контрольная сумма страницы.
        pub checksum: u32,
    }
}
