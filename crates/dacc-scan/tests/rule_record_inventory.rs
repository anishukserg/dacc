//! Мера `PatternInventory` и поле `inventory` записи `rule!` (работа w-rule-pattern-inventory):
//! скан берёт режим литералом, проверяет его тем же разбором, что читает макрос, называет меру тем
//! же текстом, что `dacc_rules::Measure::params`, и держит закрепления отдельно от известного
//! долга. Закрепление — не долг: у него нет исполнителя, и правило с инвентарём долга не имеет.
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(
    clippy::assertions_on_result_states,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 3 места на 2026-12-15")]

use dacc_scan::rules::{scan_rules, ScannedPin};

#[path = "support/rule_fixture.rs"]
mod rule_fixture;
use rule_fixture::{assert_refused, entry, fixture, NO_MOD_RS};

const INVENTORY: &str = "dacc_rules::Measure::PatternInventory { pattern: \"unsafe {\", scope: &[\"crates/**\"], production_only: true, mode: \"exact\" }";

/// Запись правила с мерой, известным долгом и закреплениями.
fn record(measure: &str, known: &str, inventory: &str) -> String {
    format!(
        "dacc_work::rule!(\"r-x\", origin: crate::adr::adr_direct_plan, measure: {measure}, known: &[{known}], inventory: &[{inventory}],);"
    )
}

/// Скан называет меру инвентаря тем же текстом, что `Measure::params`; режим бывает двух видов, а
/// сырая строка даёт тот же режим, что обычная.
#[test]
fn scanned_inventory_measures_match_the_measure_type() {
    use dacc_rules::Measure;
    let cases: [(&str, Measure); 3] = [
        (
            INVENTORY,
            Measure::PatternInventory {
                pattern: "unsafe {",
                scope: &["crates/**"],
                production_only: true,
                mode: "exact",
            },
        ),
        (
            "dacc_rules::Measure::PatternInventory { mode: r#\"ratchet-down\"#, production_only: false, scope: &[\"a/**\", \"!a/gen/**\"], pattern: \".unwrap(\" }",
            Measure::PatternInventory {
                pattern: ".unwrap(",
                scope: &["a/**", "!a/gen/**"],
                production_only: false,
                mode: "ratchet-down",
            },
        ),
        (
            "dacc_rules::Measure::PatternInventory { pattern: \"Foo<A,B>\", scope: &[\"src/**\"], production_only: true, mode: \"exact\" }",
            Measure::PatternInventory {
                pattern: "Foo<A,B>",
                scope: &["src/**"],
                production_only: true,
                mode: "exact",
            },
        ),
    ];
    for (index, (expr, measure)) in cases.into_iter().enumerate() {
        let text = record(expr, "", "");
        let root = fixture(&format!("inventory{index}"), &[("r-x.rs", &text)]);
        let rules = scan_rules(&root).unwrap_or_else(|e| panic!("{expr}: {e}"));
        assert_eq!(rules[0].measure_kind, "pattern-inventory", "{expr}");
        assert_eq!(rules[0].measure_params, measure.params(), "{expr}");
        let parsed =
            dacc_rules::MeasureBuf::parse(&rules[0].measure_kind, &rules[0].measure_params);
        assert_eq!(parsed, measure.to_buf(), "{expr}");
    }
}

/// Закрепления идут в порядке записи, с путём от корня рабочего пространства и числом; долга у
/// правила нет.
#[test]
fn an_inventory_rule_keeps_its_pins_apart_from_known_debt() {
    let text = record(
        INVENTORY,
        "",
        "(\"crates/a/src/ffi.rs\", 3), (\"crates/b/src/raw.rs\", 1),",
    );
    let root = fixture("inventory-pins", &[("r-x.rs", &text)]);
    let rules = scan_rules(&root).expect("a valid inventory rule");
    assert_eq!(
        rules[0].inventory,
        [
            ScannedPin {
                path: "crates/a/src/ffi.rs".into(),
                count: 3,
            },
            ScannedPin {
                path: "crates/b/src/raw.rs".into(),
                count: 1,
            },
        ]
    );
    assert!(rules[0].known.is_empty());
}

/// Поле необязательно: каждая прежняя запись, без `inventory`, читается как раньше и закреплений
/// не имеет; пустой список — то же самое.
#[test]
fn a_record_without_the_inventory_field_has_no_pins() {
    let root = fixture("inventory-absent", &[("r-no-mod-rs.rs", NO_MOD_RS)]);
    let rules = scan_rules(&root).expect("a record of the earlier form");
    assert!(rules[0].inventory.is_empty());
    let bare = "dacc_work::rule!(\"r-x\", origin: crate::adr::adr_direct_plan, measure: dacc_rules::Measure::PatternInventory { pattern: \"unsafe {\", scope: &[\"crates/**\"], production_only: true, mode: \"exact\" }, known: &[],);";
    let root = fixture("inventory-bare", &[("r-x.rs", bare)]);
    let rules = scan_rules(&root).expect("an inventory rule with no pins yet");
    assert!(rules[0].inventory.is_empty());
    let empty = record(INVENTORY, "", "");
    let root = fixture("inventory-empty", &[("r-x.rs", &empty)]);
    assert!(scan_rules(&root).expect("empty pins")[0]
        .inventory
        .is_empty());
}

#[test]
fn malformed_inventory_parameters_are_refused_with_the_file_and_the_reason() {
    let with = |params: &str| format!("dacc_rules::Measure::PatternInventory {{ {params} }}");
    let ok = "pattern: \"unsafe {\", scope: &[\"src/**\"], production_only: true, mode: \"exact\"";
    let control = fixture(
        "inventory-ok",
        &[("r-x.rs", &record(&with(ok), "", "(\"a/b.rs\", 1),"))],
    );
    assert!(scan_rules(&control).is_ok(), "the control record is valid");
    for (tag, params, reason) in [
        (
            "no-mode",
            "pattern: \"unsafe {\", scope: &[\"src/**\"], production_only: true",
            "mode",
        ),
        (
            "mode-const",
            "pattern: \"unsafe {\", scope: &[\"src/**\"], production_only: true, mode: EXACT",
            "string literal",
        ),
        (
            "mode-path",
            "pattern: \"unsafe {\", scope: &[\"src/**\"], production_only: true, mode: InventoryMode::Exact",
            "string literal",
        ),
        (
            "mode-unknown",
            "pattern: \"unsafe {\", scope: &[\"src/**\"], production_only: true, mode: \"Exact\"",
            "parameter `mode`",
        ),
        (
            "mode-empty",
            "pattern: \"unsafe {\", scope: &[\"src/**\"], production_only: true, mode: \"\"",
            "parameter `mode`",
        ),
        (
            "bad-pattern",
            "pattern: \"\", scope: &[\"src/**\"], production_only: true, mode: \"exact\"",
            "parameter `pattern`",
        ),
        (
            "bad-scope",
            "pattern: \"unsafe {\", scope: &[], production_only: true, mode: \"exact\"",
            "parameter `scope`",
        ),
        (
            "pins-in-the-measure",
            "pattern: \"unsafe {\", scope: &[\"src/**\"], production_only: true, mode: \"exact\", inventory: &[]",
            "unknown parameter `inventory`",
        ),
    ] {
        assert_refused(tag, &record(&with(params), "", ""), reason);
    }
}

#[test]
fn malformed_pins_are_refused_with_the_file_and_the_reason() {
    for (tag, pins, reason) in [
        ("zero", "(\"a/b.rs\", 0),", "zero"),
        (
            "duplicate",
            "(\"a/b.rs\", 1), (\"a/b.rs\", 2),",
            "duplicate inventory path `a/b.rs`",
        ),
        ("const-path", "(PATH, 1),", "string literal"),
        ("const-count", "(\"a/b.rs\", COUNT),", "integer literal"),
        ("negative", "(\"a/b.rs\", -1),", "integer literal"),
        ("string-count", "(\"a/b.rs\", \"1\"),", "integer literal"),
        ("empty-path", "(\"\", 1),", "empty"),
        ("control-path", "(\"a/\\tb.rs\", 1),", "control character"),
        ("one-field", "(\"a/b.rs\",),", "(path, count)"),
        ("three-fields", "(\"a/b.rs\", 1, 2),", "(path, count)"),
        ("not-a-tuple", "\"a/b.rs\",", "(path, count)"),
        (
            "known-struct",
            "dacc_work::Known { path: \"a/b.rs\", measure: 1, discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_gate) },",
            "(path, count)",
        ),
    ] {
        assert_refused(tag, &record(INVENTORY, "", pins), reason);
    }
    // Список — литерал `&[…]`.
    let text = "dacc_work::rule!(\"r-x\", origin: crate::adr::adr_direct_plan, measure: dacc_rules::Measure::PatternInventory { pattern: \"unsafe {\", scope: &[\"src/**\"], production_only: true, mode: \"exact\" }, known: &[], inventory: PINS,);";
    assert_refused("pins-const", text, "inventory must be a literal list");
}

/// Запись с закреплениями пишет поля в порядке `origin`, `measure`, `known`, `inventory`: макрос
/// `rule!` читает ровно этот порядок, и скан отказывает раньше компилятора, называя порядок.
#[test]
fn a_record_with_pins_must_write_its_fields_in_the_documented_order() {
    let measure = INVENTORY;
    let pins = "inventory: &[(\"a/b.rs\", 1)]";
    let origin = "origin: crate::adr::adr_direct_plan";
    let reason = "in the order origin, measure, known, inventory";
    for (tag, fields) in [
        (
            "first",
            format!("{pins}, {origin}, measure: {measure}, known: &[]"),
        ),
        (
            "middle",
            format!("{origin}, measure: {measure}, {pins}, known: &[]"),
        ),
        (
            "swapped",
            format!("measure: {measure}, {origin}, known: &[], {pins}"),
        ),
    ] {
        let text = format!("dacc_work::rule!(\"r-x\", {fields},);");
        assert_refused(tag, &text, reason);
    }
    let ordered =
        format!("dacc_work::rule!(\"r-x\", {origin}, measure: {measure}, known: &[], {pins},);");
    let root = fixture("inventory-ordered", &[("r-x.rs", &ordered)]);
    assert!(scan_rules(&root).is_ok());
}

/// Закрепления бывают только у `PatternInventory`, а известный долг у него не бывает: смешение
/// двух списков в одном `dacc.allow` по одной паре «правило — путь» не прочитать однозначно.
#[test]
fn pins_belong_to_an_inventory_rule_and_known_debt_does_not() {
    let pins = "(\"a/b.rs\", 1),";
    for (tag, measure) in [
        ("on-no-mod-rs", "dacc_rules::Measure::NoModRs"),
        (
            "on-forbidden",
            "dacc_rules::Measure::ForbiddenPattern { pattern: \"Rc\", scope: &[\"src/**\"], production_only: true }",
        ),
        (
            "on-attr",
            "dacc_rules::Measure::RequiredAttr { attr: \"#![forbid(unsafe_code)]\" }",
        ),
    ] {
        assert_refused(
            tag,
            &record(measure, "", pins),
            "inventory belongs to a PatternInventory rule",
        );
    }
    let debt = entry("a/b.rs", "1", "w_split_gate");
    assert_refused(
        "known-on-inventory",
        &record(INVENTORY, &debt, ""),
        "known debt does not apply to a PatternInventory rule",
    );
    // Пустой `inventory` у другой меры — то же, что отсутствие поля.
    let root = fixture(
        "inventory-empty-elsewhere",
        &[("r-x.rs", &record("dacc_rules::Measure::NoModRs", "", ""))],
    );
    assert!(scan_rules(&root).is_ok());
}
