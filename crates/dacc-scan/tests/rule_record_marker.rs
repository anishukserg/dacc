//! Мера `MarkerNear` в записи `rule!` (работа w-rule-marker-near): скан берёт пометку и окно
//! литералами, проверяет их тем же разбором, что читает макрос, и называет меру тем же текстом,
//! что `dacc_rules::Measure::params`.

use dacc_scan::rules::scan_rules;

#[path = "support/rule_fixture.rs"]
mod rule_fixture;
use rule_fixture::{assert_refused, entry, fixture, rule, NO_MOD_RS};

const MARKER: &str = "dacc_rules::Measure::MarkerNear { pattern: \"unsafe {\", marker: \"SAFETY:\", window: 2, scope: &[\"src/**\", \"!src/gen/**\"], production_only: true }";

/// Скан называет меру с пометкой и окном тем же текстом, что `Measure::params`; нулевое окно
/// допустимо (только строки вхождения), в отличие от нулевого предела.
#[test]
fn scanned_marker_measures_match_the_measure_type() {
    use dacc_rules::Measure;
    let cases: [(&str, Measure); 3] = [
        (
            MARKER,
            Measure::MarkerNear {
                pattern: "unsafe {",
                marker: "SAFETY:",
                window: 2,
                scope: &["src/**", "!src/gen/**"],
                production_only: true,
            },
        ),
        (
            "dacc_rules::Measure::MarkerNear { window: 0, scope: &[\"a/**\"], marker: r#\"WAL-APPEND-IGNORE-JUSTIFIED\"#, pattern: \"let _ = wal.append(\", production_only: false }",
            Measure::MarkerNear {
                pattern: "let _ = wal.append(",
                marker: "WAL-APPEND-IGNORE-JUSTIFIED",
                window: 0,
                scope: &["a/**"],
                production_only: false,
            },
        ),
        (
            "dacc_rules::Measure::MarkerNear { pattern: \"panic!(\", marker: \"a,b;c\\\\d\", window: 1_000, scope: &[\"src/**\"], production_only: true }",
            Measure::MarkerNear {
                pattern: "panic!(",
                marker: "a,b;c\\d",
                window: 1000,
                scope: &["src/**"],
                production_only: true,
            },
        ),
    ];
    for (index, (expr, measure)) in cases.into_iter().enumerate() {
        let text = NO_MOD_RS.replace("dacc_rules::Measure::NoModRs", expr);
        let root = fixture(&format!("marker{index}"), &[("r-no-mod-rs.rs", &text)]);
        let rules = scan_rules(&root).unwrap_or_else(|e| panic!("{expr}: {e}"));
        assert_eq!(rules[0].measure_kind, "marker-near", "{expr}");
        assert_eq!(rules[0].measure_params, measure.params(), "{expr}");
        let parsed =
            dacc_rules::MeasureBuf::parse(&rules[0].measure_kind, &rules[0].measure_params);
        assert_eq!(parsed, measure.to_buf(), "{expr}");
    }
}

#[test]
fn a_marker_rule_keeps_its_known_counts() {
    let known = entry("crates/dacc-cli/src/a.rs", "7", "w_split_gate");
    let root = fixture("marker-known", &[("r-x.rs", &rule(MARKER, &known))]);
    let rules = scan_rules(&root).expect("a valid marker rule");
    assert_eq!(rules[0].known[0].measure, 7);
}

#[test]
fn malformed_marker_parameters_are_refused_with_the_file_and_the_reason() {
    let with = |params: &str| format!("dacc_rules::Measure::MarkerNear {{ {params} }}");
    let ok = "pattern: \"unsafe {\", marker: \"SAFETY:\", window: 2, scope: &[\"src/**\"], production_only: true";
    let control = fixture("marker-ok", &[("r-x.rs", &rule(&with(ok), ""))]);
    assert!(scan_rules(&control).is_ok(), "the control record is valid");
    for (tag, from, to, reason) in [
        ("no-marker", "marker: \"SAFETY:\", ", "", "marker"),
        ("no-window", "window: 2, ", "", "window"),
        (
            "window-const",
            "window: 2",
            "window: WINDOW",
            "integer literal",
        ),
        (
            "window-negative",
            "window: 2",
            "window: -1",
            "integer literal",
        ),
        (
            "window-string",
            "window: 2",
            "window: \"2\"",
            "integer literal",
        ),
        (
            "marker-const",
            "marker: \"SAFETY:\"",
            "marker: MARKER",
            "string literal",
        ),
        (
            "marker-number",
            "marker: \"SAFETY:\"",
            "marker: 5",
            "string literal",
        ),
        (
            "marker-empty",
            "marker: \"SAFETY:\"",
            "marker: \"\"",
            "parameter `marker`",
        ),
        (
            "marker-blank",
            "marker: \"SAFETY:\"",
            "marker: \"  \"",
            "parameter `marker`",
        ),
        (
            "marker-delimiter",
            "marker: \"SAFETY:\"",
            "marker: \"// SAFETY:\"",
            "parameter `marker`",
        ),
        (
            "marker-newline",
            "marker: \"SAFETY:\"",
            "marker: \"a\\nb\"",
            "parameter `marker`",
        ),
        (
            "pattern-comment",
            "pattern: \"unsafe {\"",
            "pattern: \"// unsafe\"",
            "parameter `pattern`",
        ),
        (
            "empty-scope",
            "scope: &[\"src/**\"]",
            "scope: &[]",
            "parameter `scope`",
        ),
        ("extra", "window: 2", "window: 2, depth: 1", "depth"),
    ] {
        let params = ok.replace(from, to);
        assert_ne!(params, ok, "{tag}: the replacement changed nothing");
        assert_refused(tag, &rule(&with(&params), ""), reason);
    }
}

/// Нулевой предел остаётся отказом, а нулевое окно — нет: ноль в окне — значение.
#[test]
fn a_zero_limit_is_refused_and_a_zero_window_is_not() {
    let zero_limit = rule(
        "dacc_rules::Measure::FileLines { limit: 0, test_limit: 1000 }",
        "",
    );
    assert_refused("zero-limit", &zero_limit, "zero");
    let zero_window = MARKER.replace("window: 2", "window: 0");
    let root = fixture("zero-window", &[("r-x.rs", &rule(&zero_window, ""))]);
    let rules = scan_rules(&root).expect("a zero window is a value");
    assert!(
        rules[0].measure_params.contains("window=0"),
        "{}",
        rules[0].measure_params
    );
}
