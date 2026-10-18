//! Тесты частей меры `RequiredAttr`: какие атрибуты допустимы как параметр, как мера пишется в
//! проекции и что в её изменении ослабляет правило. Суждение по файлам — в
//! `tests/required_attr.rs`.

use crate::{parse_rules, render_rules, Measure, MeasureBuf, MeasureSchema, Rule, Ty};

const UNWRAP: &str = "#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]";

fn attr(text: &str) -> MeasureBuf {
    MeasureBuf::RequiredAttr {
        attr: text.to_owned(),
    }
}

/// Ошибка проверки параметра; допустимый атрибут — паника.
fn refusal(text: &str) -> String {
    attr(text)
        .validate()
        .expect_err(&format!("`{text}` was accepted"))
}

fn knobs(old: &MeasureBuf, new: &MeasureBuf) -> Vec<String> {
    old.loosened_by(new)
        .into_iter()
        .map(|l| format!("{}: {}", l.knob, l.detail))
        .collect()
}

// --- схема и проекция ---

#[test]
fn the_schema_row_names_one_text_parameter() {
    let schema = MeasureSchema::by_kind("required-attr").expect("a schema row");
    assert_eq!(schema.variant, "RequiredAttr");
    let params: Vec<(&str, Ty)> = schema.params.iter().map(|p| (p.name, p.ty)).collect();
    assert_eq!(params, [("attr", Ty::Text)]);
    assert_eq!(MeasureSchema::by_variant("RequiredAttr"), Some(schema));
}

/// Запятая и точка с запятой внутри атрибута экранируются, поэтому проекция остаётся одной
/// строкой TSV и разбирается обратно в тот же атрибут.
#[test]
fn the_attribute_is_escaped_in_the_projection_and_round_trips() {
    const M: Measure = Measure::RequiredAttr {
        attr: "#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]",
    };
    const K: &str = M.kind();
    assert_eq!(K, "required-attr");
    assert_eq!(
        M.params(),
        "attr=#![cfg_attr(not(test)\\, deny(clippy::unwrap_used\\, clippy::expect_used))]"
    );
    assert_eq!(M.scope(), None);
    let owned = M.to_buf().expect("a valid measure");
    assert_eq!(owned, attr(UNWRAP));
    assert_eq!(owned.scope(), None);

    let rules = [Rule {
        id: "r-unwrap".to_owned(),
        measure: owned,
    }];
    let text = render_rules(&rules);
    assert_eq!(text.lines().count(), 2, "{text}");
    assert_eq!(parse_rules(&text), Ok(rules.to_vec()));
}

// --- допустимый параметр: один целый внутренний атрибут ---

#[test]
fn a_whole_inner_attribute_is_accepted_in_any_layout() {
    for text in [
        UNWRAP,
        "#![forbid(unsafe_code)]",
        "#![deny(clippy::undocumented_unsafe_blocks)]",
        "#![ warn ( missing_docs ) ]",
        "#![feature(let_chains)]",
        "#![no_std]",
        "#![cfg_attr(\n    not(test),\n    deny(clippy::unwrap_used)\n)]",
    ] {
        assert_eq!(attr(text).validate(), Ok(()), "{text}");
    }
}

#[test]
fn an_attribute_that_is_not_one_whole_inner_attribute_is_refused_by_parameter() {
    for (text, reason) in [
        ("", "attribute is empty"),
        ("   \n", "attribute is empty"),
        (
            "deny(clippy::unwrap_used)",
            "inner attribute written `#![…]`",
        ),
        (
            "[deny(clippy::unwrap_used)]",
            "inner attribute written `#![…]`",
        ),
        (
            "#[deny(clippy::unwrap_used)]",
            "inner attribute written `#![…]`",
        ),
        ("#![]", "attribute names nothing"),
        ("#!deny(a)", "inner attribute written `#![…]`"),
        ("#![deny(a)] #![deny(b)]", "exactly one attribute"),
        ("#![deny(a)] fn a() {}", "exactly one attribute"),
        ("#![deny(a)", "unbalanced"),
        ("#![deny(a]", "unbalanced"),
        ("#![deny(a))]", "unbalanced"),
        ("#![doc = \"x\"]", "literal"),
        ("#![deny('a)]", "lifetime"),
        ("#![deny(a)] // note", "comment"),
        ("#![deny(a)] /* note */", "comment"),
        ("#![deny(a\u{7})]", "control character"),
    ] {
        let message = refusal(text);
        assert!(message.contains(reason), "`{text}`: {message}");
        let parsed = MeasureBuf::parse("required-attr", &format!("attr={text}"));
        let error = parsed.expect_err(&format!("`{text}` parsed"));
        assert!(error.contains("parameter `attr`:"), "`{text}`: {error}");
    }
}

// --- ослабление ---

#[test]
fn any_change_of_the_attribute_is_a_loosening_with_no_provable_direction() {
    let old = attr(UNWRAP);
    for (name, new) in [
        ("plain form", "#![deny(clippy::unwrap_used, clippy::expect_used)]"),
        (
            "forbid",
            "#![cfg_attr(not(test), forbid(clippy::unwrap_used, clippy::expect_used))]",
        ),
        (
            "more lints",
            "#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic))]",
        ),
        (
            "fewer lints",
            "#![cfg_attr(not(test), deny(clippy::unwrap_used))]",
        ),
        ("other", "#![forbid(unsafe_code)]"),
    ] {
        let got = knobs(&old, &attr(new));
        assert_eq!(got.len(), 1, "{name}: {got:?}");
        assert!(got[0].starts_with("attr changed: `#![cfg_attr(not(test),deny("), "{name}: {got:?}");
        // Обратный переход — тоже ослабление: направление изменения не доказывается.
        assert_eq!(knobs(&attr(new), &old).len(), 1, "{name} back");
    }
    assert_eq!(
        knobs(&attr("#![deny(a)]"), &attr("#![deny(b)]")),
        ["attr changed: `#![deny(a)]` -> `#![deny(b)]`"]
    );
}

/// Тот же атрибут, записанный иначе, — не изменение: проверка сравнивает токены.
#[test]
fn the_same_tokens_in_another_layout_loosen_nothing() {
    let old = attr(UNWRAP);
    assert!(knobs(
        &old,
        &attr("#![cfg_attr(not(test),deny(clippy::unwrap_used,clippy::expect_used))]")
    )
    .is_empty());
    assert!(knobs(
        &old,
        &attr("#![cfg_attr(\n  not(test),\n  deny(clippy::unwrap_used, clippy::expect_used)\n)]")
    )
    .is_empty());
    assert!(knobs(&old, &old).is_empty());
}

#[test]
fn a_change_of_kind_to_or_from_the_attribute_is_a_loosening() {
    let size = MeasureBuf::parse("file-lines", "limit=5,test_limit=5").expect("valid");
    assert_eq!(
        knobs(&attr("#![deny(a)]"), &size),
        ["measure changed: required-attr -> file-lines"]
    );
    assert_eq!(
        knobs(&size, &attr("#![deny(a)]")),
        ["measure changed: file-lines -> required-attr"]
    );
}
