//! Записи правил для тестов `rule!`: как макрос разворачивает прежнюю и новые формы полей.
//! Модуль корневой и открыт только в тестовой сборке: порождённые макросом `pub`-записи
//! должны быть достижимы, как в крейте продукта; сам `rule` остаётся закрытым.

/// Записи правил, как их разворачивает `rule!`: прежняя форма без `inventory`, в любом порядке
/// полей, и новая — с закреплениями последним полем.
pub mod records {
    pub mod bare {
        use dacc_core::AdrRef;
        use dacc_rules::Measure;

        crate::rule!("r-bare",
            origin: AdrRef::__from_scan("adr-2026-040"),
            measure: Measure::NoModRs,
            known: &[],
        );
    }

    pub mod shuffled {
        use dacc_core::AdrRef;
        use dacc_rules::Measure;

        crate::rule!("r-shuffled",
            known: &[],
            measure: Measure::NoModRs,
            origin: AdrRef::__from_scan("adr-2026-040"),
        );
    }

    pub mod pinned {
        use dacc_core::AdrRef;
        use dacc_rules::Measure;

        crate::rule!("r-pinned",
            origin: AdrRef::__from_scan("adr-2026-068"),
            measure: Measure::PatternInventory {
                pattern: "unsafe {",
                scope: &["crates/**"],
                production_only: true,
                mode: "exact",
            },
            known: &[],
            inventory: &[("crates/a/src/ffi.rs", 3), ("crates/b/src/raw.rs", 1)],
        );
    }
}

/// Записи без охвата и с охватом: поля `members` и `scope` необязательны, пишутся после `known` и
/// `inventory` и по умолчанию пусты; запись с полями прежнего порядка собирается как раньше.
pub mod reach_records {
    use dacc_core::AdrRef;
    use dacc_rules::Measure;

    macro_rules! origin {
        () => {
            AdrRef::__from_scan("adr-2026-040")
        };
    }

    pub mod plain {
        use super::*;
        crate::rule!("r-plain", origin: origin!(), measure: Measure::NoModRs, known: &[]);
    }
    pub mod reordered {
        use super::*;
        crate::rule!("r-reordered", known: &[], measure: Measure::NoModRs, origin: origin!());
    }
    pub mod members {
        use super::*;
        crate::rule!("r-members", origin: origin!(), measure: Measure::NoModRs, known: &[],
            members: &["core", "query"]);
    }
    pub mod scope {
        use super::*;
        crate::rule!("r-scope", origin: origin!(), measure: Measure::NoModRs, known: &[],
            scope: &["src/**"],);
    }
    pub mod both {
        use super::*;
        crate::rule!("r-both", origin: origin!(),
            measure: Measure::FileBytes { limit: 100 }, known: &[],
            members: &["core"], scope: &["src/**", "!src/gen/**"],);
    }
    pub mod inventory {
        use super::*;
        crate::rule!("r-inventory", origin: origin!(), measure: Measure::NoModRs, known: &[],
            inventory: &[("a.rs", 1)], members: &["core"]);
    }
}

/// Поле `tests` необязательно, пишется последним, после `scope`, и по умолчанию пусто; записи
/// без него собираются как раньше.
pub mod tests_records {
    use dacc_core::AdrRef;
    use dacc_rules::Measure;

    macro_rules! origin {
        () => {
            AdrRef::__from_scan("adr-2026-068")
        };
    }

    const LINES: Measure = Measure::FileLines {
        limit: 500,
        test_limit: 1000,
    };

    pub mod only {
        use super::*;
        crate::rule!("r-tests", origin: origin!(), measure: LINES, known: &[],
            tests: &["**/tests_*.rs", "**/*_tests/**"]);
    }
    pub mod all_fields {
        use super::*;
        crate::rule!("r-all", origin: origin!(), measure: LINES, known: &[],
            inventory: &[], members: &["core"], scope: &["src/**"], tests: &["**/test_*.rs"],);
    }
}
