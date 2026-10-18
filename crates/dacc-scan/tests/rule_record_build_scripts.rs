//! Мера `BuildScripts` в записи `rule!` (работа w-rule-build-scripts): скан берёт имена членов
//! литералами, проверяет их тем же разбором, что читает проекция, и называет меру тем же текстом,
//! что `dacc_rules::Measure::params`. Пустой перечень законен; чужое имя, повтор и всё, что не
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
            "dacc_rules::Measure::BuildScripts { allowed: &[\"dacc-doc\", \"demo-doc\"] }",
            Measure::BuildScripts {
                allowed: &["dacc-doc", "demo-doc"],
            },
        ),
        (
            "dacc_rules::Measure::BuildScripts { allowed: &[] }",
            Measure::BuildScripts { allowed: &[] },
        ),
        (
            "dacc_rules::Measure::BuildScripts { allowed: &[\"a\"] }",
            Measure::BuildScripts { allowed: &["a"] },
        ),
    ];
    for (index, (expr, measure)) in cases.into_iter().enumerate() {
        let root = fixture(&format!("scripts{index}"), &[("r-x.rs", &rule(expr, ""))]);
        let rules = scan_rules(&root).unwrap_or_else(|e| panic!("{expr}: {e}"));
        assert_eq!(rules[0].measure_kind, "build-scripts", "{expr}");
        assert_eq!(rules[0].measure_params, measure.params(), "{expr}");
        let parsed =
            dacc_rules::MeasureBuf::parse(&rules[0].measure_kind, &rules[0].measure_params);
        assert_eq!(parsed, measure.to_buf(), "{expr}");
    }
}

#[test]
fn malformed_parameters_are_refused_with_the_file_and_the_parameter() {
    let with = |params: &str| format!("dacc_rules::Measure::BuildScripts {{ {params} }}");
    let control = fixture(
        "scripts-ok",
        &[("r-x.rs", &rule(&with("allowed: &[\"a\"]"), ""))],
    );
    assert!(scan_rules(&control).is_ok(), "the control record is valid");
    for (tag, params, reason) in [
        ("no-allowed", "", "allowed"),
        ("bad-name", "allowed: &[\"a b\"]", "parameter `allowed`"),
        ("twice", "allowed: &[\"a\", \"a\"]", "parameter `allowed`"),
        ("const-list", "allowed: ALLOWED", "literal list"),
        ("const-name", "allowed: &[NAME]", "string literal"),
        ("with-kinds", "allowed: &[], kinds: &[]", "kinds"),
    ] {
        assert_refused(tag, &rule(&with(params), ""), reason);
    }
}
