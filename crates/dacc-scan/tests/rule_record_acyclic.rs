//! Мера `Acyclic` в записи `rule!` (работа w-rule-acyclic): скан берёт виды литералами, проверяет их
//! тем же разбором, что читает проекция, и называет меру тем же текстом, что
//! `dacc_rules::Measure::params`. Пустой перечень — все виды; чужой вид, повтор и всё, что не
//! литерал, — отказ с именем файла записи и параметра.

use dacc_scan::rules::scan_rules;

#[path = "support/rule_fixture.rs"]
mod rule_fixture;
use rule_fixture::{assert_refused, fixture, rule};

#[test]
fn the_scan_names_the_measure_like_the_measure_type() {
    use dacc_rules::Measure;
    let cases: [(&str, Measure); 3] = [
        (
            "dacc_rules::Measure::Acyclic { kinds: &[\"normal\", \"build\"] }",
            Measure::Acyclic {
                kinds: &["normal", "build"],
            },
        ),
        (
            "dacc_rules::Measure::Acyclic { kinds: &[] }",
            Measure::Acyclic { kinds: &[] },
        ),
        (
            "dacc_rules::Measure::Acyclic { kinds: &[\"dev\", \"normal\"] }",
            Measure::Acyclic {
                kinds: &["dev", "normal"],
            },
        ),
    ];
    for (index, (expr, measure)) in cases.into_iter().enumerate() {
        let root = fixture(&format!("cycles{index}"), &[("r-x.rs", &rule(expr, ""))]);
        let rules = scan_rules(&root).unwrap_or_else(|e| panic!("{expr}: {e}"));
        assert_eq!(rules[0].measure_kind, "acyclic", "{expr}");
        assert_eq!(rules[0].measure_params, measure.params(), "{expr}");
        let parsed =
            dacc_rules::MeasureBuf::parse(&rules[0].measure_kind, &rules[0].measure_params);
        assert_eq!(parsed, measure.to_buf(), "{expr}");
    }
}

#[test]
fn malformed_parameters_are_refused_with_the_file_and_the_parameter() {
    let with = |params: &str| format!("dacc_rules::Measure::Acyclic {{ {params} }}");
    let control = fixture("cycles-ok", &[("r-x.rs", &rule(&with("kinds: &[]"), ""))]);
    assert!(scan_rules(&control).is_ok(), "the control record is valid");
    for (tag, params, reason) in [
        ("no-kinds", "", "kinds"),
        ("bad-kind", "kinds: &[\"peer\"]", "parameter `kinds`"),
        ("twice", "kinds: &[\"dev\", \"dev\"]", "parameter `kinds`"),
        ("kinds-const", "kinds: KINDS", "literal list"),
        ("kind-const", "kinds: &[NORMAL]", "string literal"),
        ("with-reason", "kinds: &[], reason: \"why\"", "reason"),
    ] {
        assert_refused(tag, &rule(&with(params), ""), reason);
    }
}
