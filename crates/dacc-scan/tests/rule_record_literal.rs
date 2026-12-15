//! Атом шаблона в записи `rule!` (решение 70, работа w-pattern-string-literal): скан берёт шаблон
//! литералом Rust, обычным с `\"` или сырым `r#"…"#`, проверяет его тем же разбором, что читает
//! макрос, и пишет в проекцию тот же текст, что `dacc_rules::Measure::params`. Негодный шаблон
//! останавливает сборку реестра с именем файла и параметра.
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

/// Одно и то же значение шаблона, записанное обычной и сырой строкой, даёт одну проекцию, ту же, что
/// `Measure::params`, и она читается обратно в тот же шаблон.
#[test]
fn an_atom_pattern_in_an_ordinary_and_in_a_raw_string_reaches_the_projection_unchanged() {
    use dacc_rules::Measure;
    let cases: [(&str, &str); 6] = [
        // Обычная строка: кавычки атома экранированы.
        (
            "\"( \\\"PILOT_A_\\\"* | , \\\"PILOT_A_\\\"*\"",
            r#"( "PILOT_A_"* | , "PILOT_A_"*"#,
        ),
        // Сырая строка из README.
        (
            r##"r#"( "PILOT_A_"* | , "PILOT_A_"*"#"##,
            r#"( "PILOT_A_"* | , "PILOT_A_"*"#,
        ),
        // Точное значение, без учёта регистра, оба.
        (
            r###"r#""PILOT_A_RUN_PROFILE""#"###,
            r#""PILOT_A_RUN_PROFILE""#,
        ),
        (r##"r#"i"pg_catalog."*"#"##, r#"i"pg_catalog."*"#),
        // Значение с обратной чертой, запятой, точкой с запятой, табуляцией, кавычкой и `|`.
        (
            "\"\\\"a,b;c\\\\\\\\d\\\\te\\\\\\\"f|g\\\"\"",
            "\"a,b;c\\\\d\\te\\\"f|g\"",
        ),
        (
            "r#\"\"a,b;c\\\\d\\te\\\"f|g\"\"#",
            "\"a,b;c\\\\d\\te\\\"f|g\"",
        ),
    ];
    for (index, (literal, pattern)) in cases.into_iter().enumerate() {
        let text = rule(&forbidden(literal), "");
        let root = fixture(&format!("lit{index}"), &[("r-x.rs", &text)]);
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
fn a_bad_atom_stops_the_registry_build_with_the_file_and_the_parameter() {
    let control = fixture(
        "lit-ok",
        &[("r-x.rs", &rule(&forbidden("\"( \\\"A_\\\"*\""), ""))],
    );
    assert!(scan_rules(&control).is_ok(), "the control record is valid");
    for (tag, literal, reason) in [
        ("byte", "\"b\\\"x\\\"\"", "literal"),
        ("c-string", "\"c\\\"x\\\"\"", "literal"),
        ("char", "\"'x'\"", "literal"),
        ("prefix", "\"x\\\"a\\\"\"", "identifier"),
        ("raw-i", "\"ir\\\"a\\\"\"", "identifier"),
        ("empty-prefix", "\"\\\"\\\"*\"", "empty"),
        ("empty-fold", "\"i\\\"\\\"\"", "empty"),
        ("escape", "\"\\\"a\\\\q\\\"\"", "escape"),
        ("twice", "\"\\\"a\\\" | r\\\"a\\\"\"", "twice"),
        ("comment", "\"a // \\\"b\\\"\"", "comment"),
        ("open", "\"\\\"open\"", "unterminated"),
    ] {
        let text = rule(&forbidden(literal), "");
        assert_refused(&format!("lit-{tag}"), &text, "parameter `pattern`");
        assert_refused(&format!("lit-{tag}-why"), &text, reason);
    }
}

/// Атом в `MarkerNear` и `PatternInventory` проверяется так же.
#[test]
fn the_other_measures_with_a_pattern_take_an_atom_too() {
    let marker = |pattern: &str| {
        rule(
            &format!(
                "dacc_rules::Measure::MarkerNear {{ pattern: {pattern}, marker: \"ENV:\", window: 1, scope: &[\"src/**\"], production_only: true }}"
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
            &format!("lit-{tag}-ok"),
            &[("r-x.rs", &make(r##"r#"var ( "A_"* )"#"##))],
        );
        assert!(scan_rules(&ok).is_ok(), "{tag}");
        assert_refused(
            &format!("lit-{tag}-bad"),
            &make("\"var ( \\\"A\\\"* x\\\"b\\\" )\""),
            "parameter `pattern`",
        );
    }
}

/// Атрибут `RequiredAttr` атомов не берёт, как и раньше литералов: параметр назван.
#[test]
fn an_attribute_with_a_string_stops_the_registry_build() {
    let attr = |text: &str| {
        rule(
            &format!("dacc_rules::Measure::RequiredAttr {{ attr: {text} }}"),
            "",
        )
    };
    let control = fixture("lit-attr-ok", &[("r-x.rs", &attr("\"#![deny(a)]\""))]);
    assert!(scan_rules(&control).is_ok());
    for (tag, literal) in [
        ("plain", "\"#![doc = \\\"x\\\"]\""),
        ("raw", "r##\"#![doc = r\"x\"]\"##"),
        ("fold", "r#\"#![doc = i\"x\"]\"#"),
    ] {
        assert_refused(
            &format!("lit-attr-{tag}"),
            &attr(literal),
            "parameter `attr`",
        );
        assert_refused(&format!("lit-attr-{tag}-why"), &attr(literal), "literal");
    }
}

/// Кавычка атома в обычной строке `rule!` кончает строку Rust: запись не разбирается, и отказ без
/// подсказки был бы сырой ошибкой `syn`. Отказ называет файл и место и подсказывает оба способа: сырую
/// строку и обратную черту перед кавычкой.
#[test]
fn an_unescaped_quote_in_an_ordinary_string_is_refused_with_a_hint() {
    for (tag, literal) in [
        ("inner", "\"( \"PILOT_A_\"* | , \"PILOT_A_\"*\""),
        ("empty-first", "\"\"PILOT_A_\"*\""),
        ("exact", "\"\"PILOT_A_RUN_PROFILE\"\""),
    ] {
        let bad = rule(&forbidden(literal), "");
        let root = fixture(&format!("lit-quote-{tag}"), &[("r-x.rs", &bad)]);
        let file = root.join("rule/r-x.rs").display().to_string();
        let message = scan_rules(&root)
            .map(|_| ())
            .expect_err("a quote ends the Rust string")
            .to_string();
        assert!(message.contains(&file), "{tag}: {message}");
        assert!(message.contains("not parsed"), "{tag}: {message}");
        for hint in [
            "a quote inside a pattern ends an ordinary Rust string",
            "r#\"( \"A_\"* \"#",
            "\"( \\\"A_\\\"* \"",
        ] {
            assert!(message.contains(hint), "{tag}: no {hint:?}: {message}");
        }
    }
    // Контроль: оба названных способа принимаются.
    for literal in ["r#\"( \"PILOT_A_\"* \"#", "\"( \\\"PILOT_A_\\\"* \""] {
        let ok = fixture(
            "lit-quote-ok",
            &[("r-x.rs", &rule(&forbidden(literal), ""))],
        );
        assert!(scan_rules(&ok).is_ok(), "{literal}");
    }
}

/// Подсказка только там, где она к месту: файл, не разобравшийся по другой причине, её не получает —
/// ни без `pattern:`, ни с верной строкой шаблона и пропущенной запятой после неё, ни с сырой строкой.
#[test]
fn a_file_that_fails_for_another_reason_gets_no_quote_hint() {
    let missing_comma = "dacc_work::rule!(\"r-x\", origin: crate::adr::adr_direct_plan, measure: dacc_rules::Measure::ForbiddenPattern { pattern: \"a\", scope: &[\"src/**\"] production_only: true }, known: &[],);";
    let raw_missing_comma = "dacc_work::rule!(\"r-x\", origin: crate::adr::adr_direct_plan, measure: dacc_rules::Measure::ForbiddenPattern { pattern: r#\"( \"A_\"* \"#, scope: &[\"src/**\"] production_only: true }, known: &[],);";
    let escaped_missing_comma = "dacc_work::rule!(\"r-x\", origin: crate::adr::adr_direct_plan, measure: dacc_rules::Measure::ForbiddenPattern { pattern: \"( \\\"A_\\\"* \", scope: &[\"src/**\"] production_only: true }, known: &[],);";
    let no_pattern = "dacc_work::rule!(\"r-x\", origin: crate::adr::adr_direct_plan, measure: {{{";
    for (tag, broken) in [
        ("missing-comma", missing_comma),
        ("raw-missing-comma", raw_missing_comma),
        ("escaped-missing-comma", escaped_missing_comma),
        ("no-pattern", no_pattern),
    ] {
        let root = fixture(&format!("lit-no-quote-hint-{tag}"), &[("r-x.rs", broken)]);
        let message = scan_rules(&root)
            .map(|_| ())
            .expect_err("a broken file")
            .to_string();
        assert!(message.contains("not parsed"), "{tag}: {message}");
        assert!(
            !message.contains("ends an ordinary Rust string"),
            "{tag}: {message}"
        );
    }
}

/// Обе ловушки в одном файле дают обе подсказки: знак кода `\|` и кавычка атома не заслоняют друг друга.
#[test]
fn both_traps_in_one_record_give_both_hints() {
    let bad = rule(&forbidden("\"( \"A_\"* \\| b\""), "");
    let root = fixture("lit-both-hints", &[("r-x.rs", &bad)]);
    let message = scan_rules(&root)
        .map(|_| ())
        .expect_err("two traps")
        .to_string();
    assert!(message.contains("`\\|` is not an escape"), "{message}");
    assert!(
        message.contains("ends an ordinary Rust string"),
        "{message}"
    );
}
