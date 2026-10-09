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
