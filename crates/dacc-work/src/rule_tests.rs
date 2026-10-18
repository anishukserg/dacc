//! Тесты записи правила: исполнитель долга жив.

use super::*;

const LIVE: WorkRef = WorkRef::__from_scan("w-live");
const GONE: WorkRef = WorkRef::__from_scan("w-gone");
const STATES: &[(WorkRef, WorkState)] = &[(LIVE, WorkState::Started), (GONE, WorkState::Abandoned)];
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

/// Прежняя запись не меняется: закреплений у неё нет, и порядок полей по-прежнему любой.
#[test]
fn a_record_of_the_earlier_form_has_no_pins() {
    assert!(records::bare::RULE.inventory.is_empty());
    assert!(records::shuffled::RULE.inventory.is_empty());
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
