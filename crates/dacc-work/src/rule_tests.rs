//! Тесты записи правила: исполнитель долга не брошен.

use super::*;

const LIVE: WorkRef = WorkRef::__from_scan("w-live");
const GONE: WorkRef = WorkRef::__from_scan("w-gone");
const STATES: &[(WorkRef, WorkState)] = &[(LIVE, WorkState::Started), (GONE, WorkState::Abandoned)];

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
    assert!(rule_discharges_live(&rule_with(&KNOWN), STATES));
}

#[test]
fn rule_without_debt_is_trivially_live() {
    assert!(rule_discharges_live(&rule_with(&[]), &[]));
}

#[test]
fn abandoned_executor_is_refused() {
    static KNOWN: [Known; 2] = [debt(LIVE), debt(GONE)];
    assert!(!rule_discharges_live(&rule_with(&KNOWN), STATES));
}

/// Закрытый поиск: работа вне свёртки журнала исполнителем не считается.
#[test]
fn unknown_executor_is_refused() {
    static KNOWN: [Known; 1] = [debt(WorkRef::__from_scan("w-unknown"))];
    assert!(!rule_discharges_live(&rule_with(&KNOWN), STATES));
}
