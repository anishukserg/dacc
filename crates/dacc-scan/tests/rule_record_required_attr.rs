//! Мера `RequiredAttr` в записи `rule!` (работа w-rule-required-attr): скан берёт атрибут
//! строковым литералом, обычным или сырым, проверяет его тем же разбором, что читает макрос, и
//! называет меру тем же текстом, что `dacc_rules::Measure::params`. Области у меры нет, и параметр
//! `scope` в записи — отказ как неизвестный.

use dacc_scan::rules::scan_rules;

#[path = "support/rule_fixture.rs"]
mod rule_fixture;
use rule_fixture::{assert_refused, entry, fixture, rule};

const ATTR: &str = "dacc_rules::Measure::RequiredAttr { attr: \"#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]\" }";

/// Скан называет меру тем же текстом, что `Measure::params`: запятые внутри атрибута экранированы
/// так же, и сырая строка даёт тот же атрибут, что обычная.
#[test]
fn scanned_attribute_measures_match_the_measure_type() {
    use dacc_rules::Measure;
    let cases: [(&str, Measure); 3] = [
        (
            ATTR,
            Measure::RequiredAttr {
                attr: "#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]",
            },
        ),
        (
            "dacc_rules::Measure::RequiredAttr { attr: r#\"#![cfg_attr(not(test), deny(clippy::unwrap_used))]\"# }",
            Measure::RequiredAttr {
                attr: "#![cfg_attr(not(test), deny(clippy::unwrap_used))]",
            },
        ),
        (
            "dacc_rules::Measure::RequiredAttr { attr: \"#![forbid(unsafe_code)]\" }",
            Measure::RequiredAttr {
                attr: "#![forbid(unsafe_code)]",
            },
        ),
    ];
    for (index, (expr, measure)) in cases.into_iter().enumerate() {
        let root = fixture(&format!("attr{index}"), &[("r-x.rs", &rule(expr, ""))]);
        let rules = scan_rules(&root).unwrap_or_else(|e| panic!("{expr}: {e}"));
        assert_eq!(rules[0].measure_kind, "required-attr", "{expr}");
        assert_eq!(rules[0].measure_params, measure.params(), "{expr}");
        let parsed =
            dacc_rules::MeasureBuf::parse(&rules[0].measure_kind, &rules[0].measure_params);
        assert_eq!(parsed, measure.to_buf(), "{expr}");
    }
}

/// Известный долг корня — 1: скан держит запись как у остальных мер.
#[test]
fn an_attribute_rule_keeps_its_known_count() {
    let known = entry("crates/dacc-cli/src/main.rs", "1", "w_split_gate");
    let root = fixture("attr-known", &[("r-x.rs", &rule(ATTR, &known))]);
    let rules = scan_rules(&root).expect("a valid attribute rule");
    assert_eq!(rules[0].known[0].measure, 1);
}

#[test]
fn malformed_attribute_parameters_are_refused_with_the_file_and_the_reason() {
    let with = |params: &str| format!("dacc_rules::Measure::RequiredAttr {{ {params} }}");
    let ok = "attr: \"#![forbid(unsafe_code)]\"";
    let control = fixture("attr-ok", &[("r-x.rs", &rule(&with(ok), ""))]);
    assert!(scan_rules(&control).is_ok(), "the control record is valid");
    for (tag, params, reason) in [
        ("no-attr", "", "attr"),
        ("attr-const", "attr: ATTR", "string literal"),
        ("attr-number", "attr: 5", "string literal"),
        ("attr-empty", "attr: \"\"", "parameter `attr`"),
        (
            "attr-not-inner",
            "attr: \"deny(clippy::unwrap_used)\"",
            "parameter `attr`",
        ),
        (
            "attr-outer",
            "attr: \"#[deny(clippy::unwrap_used)]\"",
            "parameter `attr`",
        ),
        (
            "attr-two",
            "attr: \"#![deny(a)] #![deny(b)]\"",
            "parameter `attr`",
        ),
        (
            "attr-comment",
            "attr: \"#![deny(a)] // x\"",
            "parameter `attr`",
        ),
        (
            "attr-literal",
            "attr: \"#![cfg_attr(feature = \\\"x\\\", forbid(unsafe_code))]\"",
            "parameter `attr`",
        ),
        (
            "attr-unbalanced",
            "attr: \"#![deny(a]\"",
            "parameter `attr`",
        ),
        (
            "with-scope",
            "attr: \"#![forbid(unsafe_code)]\", scope: &[\"src/**\"]",
            "scope",
        ),
        (
            "with-flag",
            "attr: \"#![forbid(unsafe_code)]\", production_only: true",
            "production_only",
        ),
    ] {
        assert_refused(tag, &rule(&with(params), ""), reason);
    }
}
