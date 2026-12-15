//! Охват в записи `rule!` и мера `FileBytes` (работа w-rule-scope, ADR-2026-068): поля `members` и
//! `scope` необязательны и пишутся после `known` и `inventory`; скан берёт их литералами,
//! проверяет тем же разбором, что читает проекцию, и отказывает, когда названный член не входит в
//! снимок рабочего пространства. Запись без новых полей читается как прежде.
#![expect(
    clippy::assertions_on_result_states,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::format_push_string,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 5 мест на 2026-12-15")]

use std::fs;
use std::path::Path;

use dacc_scan::rules::scan_rules;

#[path = "support/rule_fixture.rs"]
mod rule_fixture;
use rule_fixture::{assert_refused, fixture, NO_MOD_RS};

const SIZE: &str = "dacc_rules::Measure::FileLines { limit: 500, test_limit: 500 }";
const ORIGIN: &str = "origin: crate::adr::adr_direct_plan";

/// Снимок рабочего пространства из имён членов: шесть полей через табуляцию.
fn snapshot(names: &[&str]) -> String {
    let mut text = String::from("# порождено cargo dacc emit workspace — не править\n");
    for name in names {
        text.push_str(&format!(
            "{name}\tcrates/{name}\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=\n"
        ));
    }
    text
}

fn write_snapshot(root: &Path, names: &[&str]) {
    fs::write(root.join("workspace.tsv"), snapshot(names)).expect("снимок записан");
}

/// Запись с мерой `measure` и необязательными полями `tail` после `known`.
fn record(measure: &str, tail: &str) -> String {
    format!("dacc_work::rule!(\"r-x\", {ORIGIN}, measure: {measure}, known: &[]{tail},);")
}

/// Запись без новых полей читается как прежде: охвата нет, снимок не нужен.
#[test]
fn a_record_without_reach_scans_as_before_and_needs_no_snapshot() {
    let root = fixture("reach-plain", &[("r-no-mod-rs.rs", NO_MOD_RS)]);
    let rules = scan_rules(&root).expect("a plain record scans");
    assert!(rules[0].members.is_empty() && rules[0].scope.is_empty());
    assert_eq!(rules[0].measure_kind, "no-mod-rs");
}

#[test]
fn members_and_scope_are_read_as_literals_and_kept_apart_from_the_measure() {
    let text = record(
        SIZE,
        ", members: &[\"alpha\", \"beta\"], scope: &[\"src/query/**\", \"!src/query/gen/**\"]",
    );
    let root = fixture("reach-read", &[("r-x.rs", &text)]);
    write_snapshot(&root, &["alpha", "beta", "gamma"]);
    let rules = scan_rules(&root).expect("a record with reach scans");
    assert_eq!(rules[0].members, ["alpha", "beta"]);
    assert_eq!(rules[0].scope, ["src/query/**", "!src/query/gen/**"]);
    assert_eq!(rules[0].measure_kind, "file-lines");
    assert_eq!(rules[0].measure_params, "limit=500,test_limit=500");

    // Каждое поле само по себе и вместе с закреплениями.
    for (tag, tail) in [
        ("members", ", members: &[\"gamma\"]"),
        ("scope", ", scope: &[\"src/**\"]"),
    ] {
        let text = record(SIZE, tail);
        let root = fixture(&format!("reach-{tag}"), &[("r-x.rs", &text)]);
        write_snapshot(&root, &["gamma"]);
        assert!(scan_rules(&root).is_ok(), "{tag}");
    }
    let inventory = "dacc_rules::Measure::PatternInventory { pattern: \"unsafe {\", scope: &[\"crates/**\"], production_only: true, mode: \"exact\" }";
    let text = record(
        inventory,
        ", inventory: &[(\"crates/alpha/src/a.rs\", 1)], members: &[\"alpha\"]",
    );
    let root = fixture("reach-inventory", &[("r-x.rs", &text)]);
    write_snapshot(&root, &["alpha"]);
    let rules = scan_rules(&root).expect("inventory and members scan");
    assert_eq!(rules[0].members, ["alpha"]);
    assert_eq!(rules[0].inventory.len(), 1);
}

/// Мера в байтах: предел литералом, нулевой отказ, как у предела строк.
#[test]
fn the_byte_measure_is_scanned_like_the_line_measure() {
    use dacc_rules::Measure;
    let text = record("dacc_rules::Measure::FileBytes { limit: 40_000 }", "");
    let root = fixture("reach-bytes", &[("r-x.rs", &text)]);
    let rules = scan_rules(&root).expect("a byte rule scans");
    assert_eq!(rules[0].measure_kind, "file-bytes");
    assert_eq!(
        rules[0].measure_params,
        Measure::FileBytes { limit: 40_000 }.params()
    );
    assert_refused(
        "reach-bytes-zero",
        &record("dacc_rules::Measure::FileBytes { limit: 0 }", ""),
        "is zero",
    );
}

/// Мера номерных частей: параметров нет, разрешённый каталог — исключение в `scope` записи, и скан
/// отдаёт область как есть (работа w-rule-part-numbered, ADR-2026-068).
#[test]
fn the_numbered_parts_rule_keeps_the_allowed_directory_as_a_scope_exclusion() {
    let text = record(
        "dacc_rules::Measure::NoNumberedParts",
        ", scope: &[\"**\", \"!**/*_hardening_tests/**\"]",
    );
    let root = fixture("reach-numbered", &[("r-x.rs", &text)]);
    let rules = scan_rules(&root).expect("a numbered parts rule scans");
    assert_eq!(rules[0].measure_kind, "no-numbered-parts");
    assert_eq!(rules[0].measure_params, "");
    assert_eq!(rules[0].scope, ["**", "!**/*_hardening_tests/**"]);
    // Область без включающего шаблона пуста, и правило ничего бы не судило.
    assert_refused(
        "reach-numbered-empty",
        &record(
            "dacc_rules::Measure::NoNumberedParts",
            ", scope: &[\"!**/*_hardening_tests/**\"]",
        ),
        "no include glob",
    );
    // Параметров у меры нет: лишнее поле — отказ.
    assert_refused(
        "reach-numbered-field",
        &record("dacc_rules::Measure::NoNumberedParts { dirs: 1 }", ""),
        "unknown parameter `dirs`",
    );
}

/// Член, которого нет в снимке, — отказ с именем члена: скан реестра, а с ним порождение проекций,
/// останавливается, а не выдаёт правило, что нигде не действует. Порождение реестра целиком
/// сверяет снимок ещё и с записями компонентов, поэтому отказ называет скан правил.
#[test]
fn a_member_absent_from_the_snapshot_is_refused_by_name() {
    let text = record(SIZE, ", members: &[\"alpha\", \"gamma\"]");
    let root = fixture("reach-unknown", &[("r-x.rs", &text)]);
    write_snapshot(&root, &["alpha", "beta"]);
    let file = root.join("rule/r-x.rs").display().to_string();
    let message = scan_rules(&root)
        .expect_err("an unknown member")
        .to_string();
    assert!(message.contains(&file), "{message}");
    assert!(
        message.contains("the member `gamma` is not in the workspace snapshot"),
        "{message}"
    );
    assert!(message.contains("members: alpha, beta"), "{message}");
}

/// Без снимка члены неизвестны: правило с `members` отказывает и подсказывает порождение снимка.
#[test]
fn members_without_a_snapshot_are_refused() {
    let text = record(SIZE, ", members: &[\"alpha\"]");
    let root = fixture("reach-no-snapshot", &[("r-x.rs", &text)]);
    let message = scan_rules(&root).expect_err("no snapshot").to_string();
    assert!(
        message.contains("no workspace snapshot") && message.contains("cargo dacc emit workspace"),
        "{message}"
    );
}

#[test]
fn reach_the_measure_cannot_take_is_refused_with_the_reason() {
    let forbidden = "dacc_rules::Measure::ForbiddenPattern { pattern: \"Rc\", scope: &[\"src/**\"], production_only: true }";
    for (tag, measure, tail, reason) in [
        (
            "own-scope",
            forbidden,
            ", scope: &[\"src/**\"]",
            "has its own `scope` parameter",
        ),
        (
            "root-scope",
            "dacc_rules::Measure::PubModCount { max: 3 }",
            ", scope: &[\"src/**\"]",
            "judges only the crate root",
        ),
        (
            "graph",
            "dacc_rules::Measure::LintsInherited",
            ", members: &[\"a\"]",
            "not judged per crate",
        ),
        ("empty-members", SIZE, ", members: &[]", "members is empty"),
        ("empty-scope", SIZE, ", scope: &[]", "scope is empty"),
        ("twice", SIZE, ", members: &[\"a\", \"a\"]", "twice"),
        ("name", SIZE, ", members: &[\"a b\"]", "member name"),
        (
            "no-include",
            SIZE,
            ", scope: &[\"!src/**\"]",
            "no include glob",
        ),
        ("not-literal", SIZE, ", members: MEMBERS", "literal list"),
        ("element", SIZE, ", members: &[NAME]", "string literal"),
        (
            "bad-glob",
            SIZE,
            ", scope: &[\"src/[a]/**\"]",
            "reserved character",
        ),
    ] {
        let root = fixture(
            &format!("reach-{tag}"),
            &[("r-x.rs", &record(measure, tail))],
        );
        write_snapshot(&root, &["a"]);
        let message = scan_rules(&root).expect_err(tag).to_string();
        assert!(message.contains(reason), "{tag}: {message}");
        assert!(
            message.contains(&root.join("rule/r-x.rs").display().to_string()),
            "{tag}: {message}"
        );
    }
}

/// Поля идут в порядке `origin`, `measure`, `known`, `inventory`, `members`, `scope`, `tests`; необязательные
/// можно опустить. Другой порядок скан отказывает раньше компилятора, называя порядок.
#[test]
fn the_optional_fields_keep_their_documented_order() {
    let reason = "in the order origin, measure, known, inventory, members, scope, tests";
    for (tag, fields) in [
        (
            "scope-first",
            format!(
                "{ORIGIN}, measure: {SIZE}, known: &[], scope: &[\"src/**\"], members: &[\"a\"]"
            ),
        ),
        (
            "members-before-known",
            format!("{ORIGIN}, measure: {SIZE}, members: &[\"a\"], known: &[]"),
        ),
        (
            "swapped",
            format!("measure: {SIZE}, {ORIGIN}, known: &[], members: &[\"a\"]"),
        ),
    ] {
        let text = format!("dacc_work::rule!(\"r-x\", {fields},);");
        let root = fixture(&format!("reach-order-{tag}"), &[("r-x.rs", &text)]);
        write_snapshot(&root, &["a"]);
        let message = scan_rules(&root).expect_err(tag).to_string();
        assert!(message.contains(reason), "{tag}: {message}");
    }
    let ordered = record(SIZE, ", members: &[\"a\"], scope: &[\"src/**\"]");
    let root = fixture("reach-order-ok", &[("r-x.rs", &ordered)]);
    write_snapshot(&root, &["a"]);
    assert!(scan_rules(&root).is_ok());
}
