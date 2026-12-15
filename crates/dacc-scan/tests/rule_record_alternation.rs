//! Альтернативы шаблона в записи `rule!` (решение 70, работа w-pattern-alternation): скан берёт
//! шаблон литералом, обычным или сырым, проверяет его тем же разбором, что читает макрос, и пишет
//! в проекцию тот же текст, что `dacc_rules::Measure::params`. Негодный шаблон останавливает
//! сборку реестра с именем файла и параметра, а не доживает до `cargo dacc emit rules`.
#![expect(
    clippy::assertions_on_result_states,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]

use dacc_scan::rules::scan_rules;

#[path = "support/rule_fixture.rs"]
mod rule_fixture;
use rule_fixture::{assert_refused, entry, fixture, rule, NO_MOD_RS};

fn forbidden(pattern_literal: &str) -> String {
    format!(
        "dacc_rules::Measure::ForbiddenPattern {{ pattern: {pattern_literal}, scope: &[\"src/**\"], production_only: true }}"
    )
}

/// Запись с вариантами и со знаком кода, обычной и сырой строкой, даёт ту же проекцию, что
/// `Measure::params`, и она читается обратно в тот же шаблон.
#[test]
fn alternatives_and_the_code_pipe_reach_the_projection_unchanged() {
    use dacc_rules::Measure;
    let cases: [(&str, Measure); 4] = [
        (
            "\".unwrap( | .expect(\"",
            Measure::ForbiddenPattern {
                pattern: ".unwrap( | .expect(",
                scope: &["src/**"],
                production_only: true,
            },
        ),
        (
            "\"a \\\\|\\\\| b | c\"",
            Measure::ForbiddenPattern {
                pattern: "a \\|\\| b | c",
                scope: &["src/**"],
                production_only: true,
            },
        ),
        (
            "r\"a \\|\\| b | c\"",
            Measure::ForbiddenPattern {
                pattern: "a \\|\\| b | c",
                scope: &["src/**"],
                production_only: true,
            },
        ),
        (
            "r#\"\\|x\\| | f(\\|\"#",
            Measure::ForbiddenPattern {
                pattern: "\\|x\\| | f(\\|",
                scope: &["src/**"],
                production_only: true,
            },
        ),
    ];
    for (index, (literal, measure)) in cases.into_iter().enumerate() {
        let text = NO_MOD_RS.replace("dacc_rules::Measure::NoModRs", &forbidden(literal));
        let root = fixture(&format!("alt{index}"), &[("r-no-mod-rs.rs", &text)]);
        let rules = scan_rules(&root).unwrap_or_else(|e| panic!("{literal}: {e}"));
        assert_eq!(rules[0].measure_kind, "forbidden-pattern", "{literal}");
        assert_eq!(rules[0].measure_params, measure.params(), "{literal}");
        let parsed =
            dacc_rules::MeasureBuf::parse(&rules[0].measure_kind, &rules[0].measure_params);
        assert_eq!(parsed, measure.to_buf(), "{literal}");
    }
}

/// Шаблоны, что негодны по решению 70, останавливают сборку реестра: файл, параметр и причина.
#[test]
fn a_bad_alternation_stops_the_registry_build_with_the_file_and_the_parameter() {
    let control = fixture("alt-ok", &[("r-x.rs", &rule(&forbidden("\"a | b\""), ""))]);
    assert!(scan_rules(&control).is_ok(), "the control record is valid");
    for (tag, literal, reason) in [
        ("empty-middle", "\"a || b\"", "empty alternative"),
        ("empty-edges", "\"|x|\"", "empty alternative"),
        ("empty-tail", "\"a |\"", "empty alternative"),
        ("hint", "\"a || b\"", "\\|"),
        ("duplicate", "\"a b | a  b\"", "twice"),
        ("lone-backslash", "\"a \\\\ b\"", "`\\`"),
        ("backslash-at-end", "\"a \\\\\"", "`\\`"),
        ("literal-in-alternative", "\"a | 42\"", "literal"),
    ] {
        let text = rule(&forbidden(literal), "");
        assert_refused(&format!("alt-{tag}"), &text, "parameter `pattern`");
        assert_refused(&format!("alt-{tag}-why"), &text, reason);
    }
}

#[test]
fn an_attribute_with_a_pipe_stops_the_registry_build() {
    let attr = |text: &str| {
        rule(
            &format!("dacc_rules::Measure::RequiredAttr {{ attr: \"{text}\" }}"),
            "",
        )
    };
    let control = fixture("alt-attr-ok", &[("r-x.rs", &attr("#![deny(a)]"))]);
    assert!(scan_rules(&control).is_ok());
    assert_refused(
        "alt-attr",
        &attr("#![deny(a)] | #![deny(b)]"),
        "parameter `attr`",
    );
    assert_refused(
        "alt-attr-why",
        &attr("#![deny(a)] | #![deny(b)]"),
        "alternative",
    );
}

/// Знак кода в шаблоне записи долга не мешает: долг и закрепления читаются, как раньше.
#[test]
fn a_record_with_alternatives_keeps_its_known_counts() {
    let known = entry("crates/dacc-cli/src/a.rs", "3", "w_split_gate");
    let root = fixture(
        "alt-known",
        &[(
            "r-x.rs",
            &rule(&forbidden("\".unwrap( | .expect(\""), &known),
        )],
    );
    let rules = scan_rules(&root).expect("a valid record");
    assert_eq!(rules[0].known[0].measure, 3);
}

/// `\|` в обычной строке Rust — не экранировка, и файл записи не разбирается. Отказ называет файл и
/// место и подсказывает, как записать знак кода: сырой строкой или удвоенной чертой.
#[test]
fn a_backslash_pipe_in_an_ordinary_string_is_refused_with_a_hint_to_the_raw_string() {
    let bad = rule(&forbidden("\"a \\| b\""), "");
    let root = fixture("alt-cooked-pipe", &[("r-x.rs", &bad)]);
    let file = root.join("rule/r-x.rs").display().to_string();
    let message = scan_rules(&root)
        .map(|_| ())
        .expect_err("an unknown escape is not a pattern")
        .to_string();
    assert!(message.contains(&file), "{message}");
    assert!(message.contains("not parsed"), "{message}");
    for hint in ["ordinary Rust string", "r\"a \\| b\"", "\"a \\\\| b\""] {
        assert!(message.contains(hint), "no {hint:?}: {message}");
    }
    // Контроль: оба названных способа принимаются.
    for literal in ["r\"a \\| b\"", "\"a \\\\| b\""] {
        let ok = fixture("alt-pipe-ok", &[("r-x.rs", &rule(&forbidden(literal), ""))]);
        assert!(scan_rules(&ok).is_ok(), "{literal}");
    }
}

/// Подсказка только там, где она к месту: файл, не разобравшийся по другой причине, её не получает.
#[test]
fn a_file_that_fails_for_another_reason_gets_no_pipe_hint() {
    let broken = "dacc_work::rule!(\"r-x\", origin: crate::adr::adr_direct_plan, measure: {{{";
    let root = fixture("alt-no-hint", &[("r-x.rs", broken)]);
    let message = scan_rules(&root)
        .map(|_| ())
        .expect_err("a broken file")
        .to_string();
    assert!(message.contains("not parsed"), "{message}");
    assert!(!message.contains("ordinary Rust string"), "{message}");
}
