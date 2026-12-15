//! Поле `tests` записи `rule!` (работа w-rule-test-paths, ADR-2026-068): тестовые пути правила —
//! необязательное поле последним после `scope`; скан берёт его литералом, проверяет тем же
//! `Rule::validate`, что читает проекцию, и отказывает мере, которая тесты не различает. Запись
//! без поля читается как прежде.
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::assertions_on_result_states,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use dacc_scan::rules::scan_rules;

#[path = "support/rule_fixture.rs"]
mod rule_fixture;
use rule_fixture::{assert_refused, fixture, NO_MOD_RS};

const LINES: &str = "dacc_rules::Measure::FileLines { limit: 500, test_limit: 500 }";
const ORIGIN: &str = "origin: crate::adr::adr_direct_plan";
const FORBIDDEN: &str = "dacc_rules::Measure::ForbiddenPattern { pattern: \"Rc\", scope: &[\"src/**\"], production_only: true }";

/// Запись с мерой `measure` и необязательными полями `tail` после `known`.
fn record(measure: &str, tail: &str) -> String {
    format!("dacc_work::rule!(\"r-x\", {ORIGIN}, measure: {measure}, known: &[]{tail},);")
}

#[test]
fn a_record_without_the_field_scans_as_before() {
    let root = fixture("tests-plain", &[("r-no-mod-rs.rs", NO_MOD_RS)]);
    let rules = scan_rules(&root).expect("a plain record scans");
    assert!(rules[0].tests.is_empty());
}

#[test]
fn the_field_is_read_as_a_literal_list_beside_the_measure() {
    let text = record(
        LINES,
        ", tests: &[\"**/tests_*.rs\", \"**/test_*.rs\", \"**/*_tests/**\"]",
    );
    let root = fixture("tests-read", &[("r-x.rs", &text)]);
    let rules = scan_rules(&root).expect("a record with tests scans");
    assert_eq!(
        rules[0].tests,
        ["**/tests_*.rs", "**/test_*.rs", "**/*_tests/**"]
    );
    assert_eq!(rules[0].measure_params, "limit=500,test_limit=500");
    assert!(rules[0].scope.is_empty() && rules[0].members.is_empty());

    // Мера с шаблоном берёт поле при `production_only`.
    let text = record(FORBIDDEN, ", tests: &[\"**/test_*.rs\"]");
    let root = fixture("tests-forbidden", &[("r-x.rs", &text)]);
    assert_eq!(scan_rules(&root).expect("scans")[0].tests, ["**/test_*.rs"]);
}

/// Мера, которая тестов не различает, и мера с шаблоном без `production_only` поле отказывают, как
/// и проекция; пустой список, исключение и негодный шаблон — тоже.
#[test]
fn a_field_the_measure_cannot_take_is_refused_with_the_reason() {
    let searching = "dacc_rules::Measure::ForbiddenPattern { pattern: \"Rc\", scope: &[\"src/**\"], production_only: false }";
    for (tag, measure, tail, reason) in [
        (
            "bytes",
            "dacc_rules::Measure::FileBytes { limit: 100 }",
            ", tests: &[\"**/test_*.rs\"]",
            "does not tell test files from production files",
        ),
        (
            "no-mod-rs",
            "dacc_rules::Measure::NoModRs",
            ", tests: &[\"**/test_*.rs\"]",
            "takes no test paths",
        ),
        (
            "graph",
            "dacc_rules::Measure::LintsInherited",
            ", tests: &[\"**/test_*.rs\"]",
            "takes no test paths",
        ),
        (
            "searches-tests",
            searching,
            ", tests: &[\"**/test_*.rs\"]",
            "searches test code too",
        ),
        ("empty", LINES, ", tests: &[]", "tests is empty"),
        (
            "exclusion",
            LINES,
            ", tests: &[\"!**/gen/**\"]",
            "is an exclusion",
        ),
        (
            "bad-glob",
            LINES,
            ", tests: &[\"src/[a]/**\"]",
            "reserved character",
        ),
        ("not-literal", LINES, ", tests: TESTS", "literal list"),
        ("element", LINES, ", tests: &[GLOB]", "string literal"),
    ] {
        assert_refused(&format!("tests-{tag}"), &record(measure, tail), reason);
    }
}

/// Поле пишется последним: после `scope`, а перед ним — остальные необязательные.
#[test]
fn the_field_comes_last_in_the_documented_order() {
    let reason = "in the order origin, measure, known, inventory, members, scope, tests";
    for (tag, fields) in [
        (
            "before-scope",
            format!(
                "{ORIGIN}, measure: {LINES}, known: &[], tests: &[\"**/test_*.rs\"], scope: &[\"src/**\"]"
            ),
        ),
        (
            "before-known",
            format!("{ORIGIN}, measure: {LINES}, tests: &[\"**/test_*.rs\"], known: &[]"),
        ),
    ] {
        let text = format!("dacc_work::rule!(\"r-x\", {fields},);");
        assert_refused(&format!("tests-order-{tag}"), &text, reason);
    }
    let ordered = record(LINES, ", scope: &[\"src/**\"], tests: &[\"**/test_*.rs\"]");
    let root = fixture("tests-order-ok", &[("r-x.rs", &ordered)]);
    assert!(scan_rules(&root).is_ok());
}
