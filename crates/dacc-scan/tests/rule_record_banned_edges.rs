//! Мера `BannedEdges` в записи `rule!` (работа w-rule-banned-edges): скан берёт имена членов, виды и
//! причину литералами, проверяет их тем же разбором, что читает проекция, и называет меру тем же
//! текстом, что `dacc_rules::Measure::params`. Пустая причина, чужой вид, ребро в самого себя и всё,
//! что не литерал, — отказ с именем файла записи и параметра.

use dacc_scan::rules::scan_rules;

#[path = "support/rule_fixture.rs"]
mod rule_fixture;
use rule_fixture::{assert_refused, fixture, rule};

const EDGE: &str = "dacc_rules::Measure::BannedEdges { from: \"dacc-core\", to: \"dacc-cli\", kinds: &[\"normal\", \"build\"], reason: \"the core stays below the tool, always\" }";

/// Скан называет меру тем же текстом, что `Measure::params`: запятая в причине экранирована так же,
/// пустой перечень видов даёт пустое значение, а разобранная мера равна записи.
#[test]
fn the_scan_names_the_measure_like_the_measure_type() {
    use dacc_rules::Measure;
    let cases: [(&str, Measure); 3] = [
        (
            EDGE,
            Measure::BannedEdges {
                from: "dacc-core",
                to: "dacc-cli",
                kinds: &["normal", "build"],
                reason: "the core stays below the tool, always",
            },
        ),
        (
            "dacc_rules::Measure::BannedEdges { from: \"a\", to: \"b\", kinds: &[], reason: r#\"no \"tool\" here\"# }",
            Measure::BannedEdges {
                from: "a",
                to: "b",
                kinds: &[],
                reason: "no \"tool\" here",
            },
        ),
        (
            "dacc_rules::Measure::BannedEdges { reason: \"why\", kinds: &[\"dev\"], to: \"b\", from: \"a\" }",
            Measure::BannedEdges {
                from: "a",
                to: "b",
                kinds: &["dev"],
                reason: "why",
            },
        ),
    ];
    for (index, (expr, measure)) in cases.into_iter().enumerate() {
        let root = fixture(&format!("edge{index}"), &[("r-x.rs", &rule(expr, ""))]);
        let rules = scan_rules(&root).unwrap_or_else(|e| panic!("{expr}: {e}"));
        assert_eq!(rules[0].measure_kind, "banned-edges", "{expr}");
        assert_eq!(rules[0].measure_params, measure.params(), "{expr}");
        let parsed =
            dacc_rules::MeasureBuf::parse(&rules[0].measure_kind, &rules[0].measure_params);
        assert_eq!(parsed, measure.to_buf(), "{expr}");
    }
}

#[test]
fn malformed_parameters_are_refused_with_the_file_and_the_parameter() {
    let with = |params: &str| format!("dacc_rules::Measure::BannedEdges {{ {params} }}");
    let ok = "from: \"a\", to: \"b\", kinds: &[], reason: \"why\"";
    let control = fixture("edge-ok", &[("r-x.rs", &rule(&with(ok), ""))]);
    assert!(scan_rules(&control).is_ok(), "the control record is valid");
    for (tag, params, reason) in [
        ("no-reason", "from: \"a\", to: \"b\", kinds: &[]", "reason"),
        (
            "no-kinds",
            "from: \"a\", to: \"b\", reason: \"why\"",
            "kinds",
        ),
        (
            "empty-reason",
            "from: \"a\", to: \"b\", kinds: &[], reason: \"\"",
            "parameter `reason`",
        ),
        (
            "blank-reason",
            "from: \"a\", to: \"b\", kinds: &[], reason: \"  \"",
            "parameter `reason`",
        ),
        (
            "same-member",
            "from: \"a\", to: \"a\", kinds: &[], reason: \"why\"",
            "parameter `to`",
        ),
        (
            "bad-kind",
            "from: \"a\", to: \"b\", kinds: &[\"peer\"], reason: \"why\"",
            "parameter `kinds`",
        ),
        (
            "twice",
            "from: \"a\", to: \"b\", kinds: &[\"dev\", \"dev\"], reason: \"why\"",
            "parameter `kinds`",
        ),
        (
            "bad-name",
            "from: \"a b\", to: \"b\", kinds: &[], reason: \"why\"",
            "parameter `from`",
        ),
        (
            "reason-const",
            "from: \"a\", to: \"b\", kinds: &[], reason: WHY",
            "string literal",
        ),
        (
            "kinds-const",
            "from: \"a\", to: \"b\", kinds: KINDS, reason: \"why\"",
            "literal list",
        ),
        (
            "with-scope",
            "from: \"a\", to: \"b\", kinds: &[], reason: \"why\", scope: &[\"src/**\"]",
            "scope",
        ),
    ] {
        assert_refused(tag, &rule(&with(params), ""), reason);
    }
}
