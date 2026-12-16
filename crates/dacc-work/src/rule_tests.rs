//! Тесты записи правила: исполнитель долга жив.

use super::*;

const LIVE: WorkRef = WorkRef::__from_scan("w-live");
const GONE: WorkRef = WorkRef::__from_scan("w-gone");
const STATES: &[(WorkRef, WorkState)] = &[(LIVE, WorkState::Started), (GONE, WorkState::Abandoned)];
/// Пустой перечень имён: поля `members`, `scope` и `tests` записи правила.
const NO_NAMES: &[&str] = &[];
const OPEN: DebtRef = DebtRef::__from_scan("TD-open");
const CLOSED: DebtRef = DebtRef::__from_scan("TD-closed");
const DEBTS: &[(DebtRef, DebtStatus)] = &[(OPEN, DebtStatus::Open), (CLOSED, DebtStatus::Closed)];

fn rule_with(known: &'static [Known]) -> Rule {
    Rule {
        id: "r-x",
        origin: AdrRef::__from_scan("adr-2026-040"),
        measure: Measure::NoModRs,
        known,
        inventory: &[],
        members: &[],
        scope: &[],
        tests: &[],
    }
}

const fn debt(work: WorkRef) -> Known {
    Known {
        path: "src/a.rs",
        measure: 600,
        discharge: DebtDischarge::ByWork(work),
    }
}

#[test]
fn live_executor_discharges_a_debt() {
    static KNOWN: [Known; 1] = [debt(LIVE)];
    assert!(rule_discharges_live(&rule_with(&KNOWN), STATES, DEBTS));
}

#[test]
fn rule_without_debt_is_trivially_live() {
    assert!(rule_discharges_live(&rule_with(&[]), &[], &[]));
}

#[test]
fn abandoned_executor_is_refused() {
    static KNOWN: [Known; 2] = [debt(LIVE), debt(GONE)];
    assert!(!rule_discharges_live(&rule_with(&KNOWN), STATES, DEBTS));
}

/// Закрытый поиск: работа вне свёртки журнала исполнителем не считается.
#[test]
fn unknown_executor_is_refused() {
    static KNOWN: [Known; 1] = [debt(WorkRef::__from_scan("w-unknown"))];
    assert!(!rule_discharges_live(&rule_with(&KNOWN), STATES, DEBTS));
}

const fn by_debt(debt: DebtRef) -> Known {
    Known {
        path: "src/a.rs",
        measure: 600,
        discharge: DebtDischarge::ByDebt(debt),
    }
}

#[test]
fn open_product_debt_discharges_a_debt() {
    static KNOWN: [Known; 2] = [debt(LIVE), by_debt(OPEN)];
    assert!(rule_discharges_live(&rule_with(&KNOWN), STATES, DEBTS));
    assert!(debt_is_open(OPEN, DEBTS));
}

#[test]
fn closed_product_debt_is_refused() {
    static KNOWN: [Known; 2] = [debt(LIVE), by_debt(CLOSED)];
    assert!(!rule_discharges_live(&rule_with(&KNOWN), STATES, DEBTS));
    assert!(!debt_is_open(CLOSED, DEBTS));
}

/// Закрытый поиск: долг вне таблицы статусов исполнителем не считается.
#[test]
fn unknown_product_debt_is_refused() {
    static KNOWN: [Known; 1] = [by_debt(DebtRef::__from_scan("TD-unknown"))];
    assert!(!rule_discharges_live(&rule_with(&KNOWN), STATES, DEBTS));
    assert!(!rule_discharges_live(&rule_with(&KNOWN), STATES, &[]));
}

// --- поле inventory (работа w-rule-pattern-inventory) ---

/// Записи правил, как их разворачивает `rule!`: прежняя форма без `inventory`, в любом порядке
/// полей, и новая — с закреплениями последним полем.
mod records {
    pub(crate) mod bare {
        use dacc_core::AdrRef;
        use dacc_rules::Measure;

        crate::rule!("r-bare",
            origin: AdrRef::__from_scan("adr-2026-040"),
            measure: Measure::NoModRs,
            known: &[],
        );
    }

    pub(crate) mod shuffled {
        use dacc_core::AdrRef;
        use dacc_rules::Measure;

        crate::rule!("r-shuffled",
            known: &[],
            measure: Measure::NoModRs,
            origin: AdrRef::__from_scan("adr-2026-040"),
        );
    }

    pub(crate) mod pinned {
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

/// Прежняя запись не меняется: закреплений у неё нет, и порядок полей по-прежнему любой.
#[test]
fn a_record_of_the_earlier_form_has_no_pins() {
    assert_eq!(records::bare::RULE.inventory, &[]);
    assert_eq!(records::shuffled::RULE.inventory, &[]);
    assert_eq!(records::shuffled::RULE.id, "r-shuffled");
}

#[test]
fn a_record_with_pins_keeps_them_in_the_order_of_writing() {
    let rule = &records::pinned::RULE;
    assert_eq!(rule.id, "r-pinned");
    assert_eq!(
        rule.inventory,
        [("crates/a/src/ffi.rs", 3), ("crates/b/src/raw.rs", 1)]
    );
    // Закрепление не долг: долга у правила нет, и сверка исполнителей его не касается.
    assert!(rule.known.is_empty());
    assert!(rule_discharges_live(rule, &[], &[]));
}

// --- охват в записи rule! (работа w-rule-scope) ---

/// Записи без охвата и с охватом: поля `members` и `scope` необязательны, пишутся после `known` и
/// `inventory` и по умолчанию пусты; запись с полями прежнего порядка собирается как раньше.
mod reach_records {
    use dacc_core::AdrRef;
    use dacc_rules::Measure;

    macro_rules! origin {
        () => {
            AdrRef::__from_scan("adr-2026-040")
        };
    }

    pub(crate) mod plain {
        use super::*;
        crate::rule!("r-plain", origin: origin!(), measure: Measure::NoModRs, known: &[]);
    }
    pub(crate) mod reordered {
        use super::*;
        crate::rule!("r-reordered", known: &[], measure: Measure::NoModRs, origin: origin!());
    }
    pub(crate) mod members {
        use super::*;
        crate::rule!("r-members", origin: origin!(), measure: Measure::NoModRs, known: &[],
            members: &["core", "query"]);
    }
    pub(crate) mod scope {
        use super::*;
        crate::rule!("r-scope", origin: origin!(), measure: Measure::NoModRs, known: &[],
            scope: &["src/**"],);
    }
    pub(crate) mod both {
        use super::*;
        crate::rule!("r-both", origin: origin!(),
            measure: Measure::FileBytes { limit: 100 }, known: &[],
            members: &["core"], scope: &["src/**", "!src/gen/**"],);
    }
    pub(crate) mod inventory {
        use super::*;
        crate::rule!("r-inventory", origin: origin!(), measure: Measure::NoModRs, known: &[],
            inventory: &[("a.rs", 1)], members: &["core"]);
    }
}

#[test]
fn a_record_without_reach_has_empty_members_and_scope() {
    for rule in [&reach_records::plain::RULE, &reach_records::reordered::RULE] {
        assert!(rule.members.is_empty() && rule.scope.is_empty());
        assert_eq!(rule.inventory, &[]);
    }
}

#[test]
fn the_optional_fields_fill_members_and_scope_and_default_the_rest() {
    assert_eq!(reach_records::members::RULE.members, ["core", "query"]);
    assert_eq!(reach_records::members::RULE.scope, NO_NAMES);
    assert_eq!(reach_records::scope::RULE.members, NO_NAMES);
    assert_eq!(reach_records::scope::RULE.scope, ["src/**"]);
    assert_eq!(reach_records::both::RULE.members, ["core"]);
    assert_eq!(reach_records::both::RULE.scope, ["src/**", "!src/gen/**"]);
    assert_eq!(reach_records::both::RULE.inventory, &[]);
    assert_eq!(reach_records::inventory::RULE.inventory, [("a.rs", 1)]);
    assert_eq!(reach_records::inventory::RULE.members, ["core"]);
}

// --- тестовые пути в записи rule! (работа w-rule-test-paths) ---

/// Поле `tests` необязательно, пишется последним, после `scope`, и по умолчанию пусто; записи
/// без него собираются как раньше.
mod tests_records {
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

    pub(crate) mod only {
        use super::*;
        crate::rule!("r-tests", origin: origin!(), measure: LINES, known: &[],
            tests: &["**/tests_*.rs", "**/*_tests/**"]);
    }
    pub(crate) mod all_fields {
        use super::*;
        crate::rule!("r-all", origin: origin!(), measure: LINES, known: &[],
            inventory: &[], members: &["core"], scope: &["src/**"], tests: &["**/test_*.rs"],);
    }
}

#[test]
fn the_tests_field_fills_the_test_paths_and_defaults_to_empty() {
    assert_eq!(
        tests_records::only::RULE.tests,
        ["**/tests_*.rs", "**/*_tests/**"]
    );
    assert_eq!(tests_records::only::RULE.members, NO_NAMES);
    assert_eq!(tests_records::only::RULE.scope, NO_NAMES);
    assert_eq!(tests_records::all_fields::RULE.tests, ["**/test_*.rs"]);
    assert_eq!(tests_records::all_fields::RULE.scope, ["src/**"]);
    // Записи прежнего вида тестовых путей не имеют.
    assert_eq!(reach_records::plain::RULE.tests, NO_NAMES);
    assert_eq!(reach_records::both::RULE.tests, NO_NAMES);
    assert_eq!(records::pinned::RULE.tests, NO_NAMES);
}
