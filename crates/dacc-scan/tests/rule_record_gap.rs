//! Ограниченный разрыв `..N` в записи `rule!` (решение 70, работа w-pattern-gap): скан берёт шаблон с
//! разрывом литералом Rust, проверяет его тем же разбором, что читает макрос, и пишет в проекцию тот же
//! текст, что `dacc_rules::Measure::params`. Негодный разрыв останавливает сборку реестра с именем
//! файла и параметра, а `RequiredAttr` разрыва не берёт.
#![expect(clippy::as_conversions, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::assertions_on_result_states,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::needless_raw_string_hashes,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(trivial_casts, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use dacc_scan::rules::scan_rules;

#[path = "support/rule_fixture.rs"]
mod rule_fixture;
use rule_fixture::{assert_refused, fixture, rule};

fn forbidden(pattern_literal: &str) -> String {
    format!(
        "dacc_rules::Measure::ForbiddenPattern {{ pattern: {pattern_literal}, scope: &[\"src/**\"], production_only: true }}"
    )
}

/// Один шаблон с разрывом, записанный обычной и сырой строкой, даёт одну проекцию, ту же, что
/// `Measure::params`, и она читается обратно в тот же шаблон.
#[test]
fn a_gapped_pattern_in_an_ordinary_and_in_a_raw_string_reaches_the_projection_unchanged() {
    use dacc_rules::Measure;
    let cases: [(&str, &str); 3] = [
        ("\"load ( ) ..12 . ok ( )\"", "load ( ) ..12 . ok ( )"),
        (
            "r#\"assert ! ( ..32 . is_ok ( ) ) ;\"#",
            "assert ! ( ..32 . is_ok ( ) ) ;",
        ),
        // Разрыв рядом с атомом и знаком кода `|`: записано сырой строкой.
        (
            r###"r#"f ( "a,b"* ..3 \| ..1 x"#"###,
            r#"f ( "a,b"* ..3 \| ..1 x"#,
        ),
    ];
    for (index, (literal, pattern)) in cases.into_iter().enumerate() {
        let text = rule(&forbidden(literal), "");
        let root = fixture(&format!("gap{index}"), &[("r-x.rs", &text)]);
        let rules = scan_rules(&root).unwrap_or_else(|e| panic!("{literal}: {e}"));
        let measure = Measure::ForbiddenPattern {
            pattern,
            scope: &["src/**"],
            production_only: true,
        };
        assert_eq!(rules[0].measure_kind, "forbidden-pattern", "{literal}");
        assert_eq!(rules[0].measure_params, measure.params(), "{literal}");
        let parsed =
            dacc_rules::MeasureBuf::parse(&rules[0].measure_kind, &rules[0].measure_params);
        assert_eq!(parsed, measure.to_buf(), "{literal}");
        assert_eq!(
            parsed.expect("parsed").validate(),
            Ok(()),
            "{literal}: the scan and the reader agree on the pattern"
        );
    }
}

/// Шаблоны, что негодны по решению 70, останавливают сборку реестра: файл, параметр и причина.
#[test]
fn a_bad_gap_stops_the_registry_build_with_the_file_and_the_parameter() {
    let control = fixture(
        "gap-ok",
        &[("r-x.rs", &rule(&forbidden("\"a ..64 b\""), ""))],
    );
    assert!(scan_rules(&control).is_ok(), "the control record is valid");
    for (tag, literal, reason) in [
        ("zero", "\"a ..0 b\"", "out of range"),
        ("big", "\"a ..65 b\"", "out of range"),
        ("zeros", "\"a ..08 b\"", "leading zero"),
        ("hex", "\"a ..0x8 b\"", "plain decimal"),
        ("suffix", "\"a ..8u8 b\"", "plain decimal"),
        ("point", "\"a ..8.5 b\"", "plain decimal"),
        ("dots", "\"a ...8 b\"", "exactly two dots"),
        ("apart", "\"a .. 8 b\"", "written `..N`"),
        ("start", "\"..3 a\"", "start of an alternative"),
        ("end", "\"a ..3\"", "end of an alternative"),
        ("twice", "\"a ..2 ..3 b\"", "two gaps in a row"),
        ("five", "\"a ..1 b ..1 c ..1 d ..1 e ..1 f\"", "at most 4"),
    ] {
        let text = rule(&forbidden(literal), "");
        assert_refused(&format!("gap-{tag}"), &text, "parameter `pattern`");
        assert_refused(&format!("gap-{tag}-why"), &text, reason);
    }
}

/// Разрыв в `MarkerNear` и `PatternInventory` проверяется так же.
#[test]
fn the_other_measures_with_a_pattern_take_a_gap_too() {
    let marker = |pattern: &str| {
        rule(
            &format!(
                "dacc_rules::Measure::MarkerNear {{ pattern: {pattern}, marker: \"OK:\", window: 1, scope: &[\"src/**\"], production_only: true }}"
            ),
            "",
        )
    };
    let inventory = |pattern: &str| {
        rule(
            &format!(
                "dacc_rules::Measure::PatternInventory {{ pattern: {pattern}, scope: &[\"src/**\"], production_only: true, mode: \"exact\" }}"
            ),
            "",
        )
    };
    for (tag, make) in [
        ("marker", &marker as &dyn Fn(&str) -> String),
        ("inventory", &inventory),
    ] {
        let ok = fixture(
            &format!("gap-{tag}-ok"),
            &[("r-x.rs", &make("\"a ..3 b\""))],
        );
        assert!(scan_rules(&ok).is_ok(), "{tag}");
        assert_refused(
            &format!("gap-{tag}-bad"),
            &make("\"a ..3\""),
            "parameter `pattern`",
        );
    }
}

/// Атрибут `RequiredAttr` разрыва не берёт: число в нём отказ, параметр назван.
#[test]
fn an_attribute_with_a_gap_stops_the_registry_build() {
    let attr = |text: &str| {
        rule(
            &format!("dacc_rules::Measure::RequiredAttr {{ attr: {text} }}"),
            "",
        )
    };
    let control = fixture("gap-attr-ok", &[("r-x.rs", &attr("\"#![deny(a)]\""))]);
    assert!(scan_rules(&control).is_ok());
    assert_refused(
        "gap-attr",
        &attr("\"#![cfg(a ..3 b)]\""),
        "parameter `attr`",
    );
    assert_refused("gap-attr-why", &attr("\"#![cfg(a ..3 b)]\""), "literal");
}
