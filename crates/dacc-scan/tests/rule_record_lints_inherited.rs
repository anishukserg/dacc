//! Мера `LintsInherited` в записи `rule!` (работа w-rule-lints-inherited): у меры графа нет ни
//! параметров, ни области, поэтому скан называет её тем же именем, что `Measure::kind`, и любой
//! параметр в записи — отказ как неизвестный. Известный долг — манифест члена с мерой 1.

use dacc_scan::rules::scan_rules;

#[path = "support/rule_fixture.rs"]
mod rule_fixture;
use rule_fixture::{assert_refused, entry, fixture, rule};

const MEASURE: &str = "dacc_rules::Measure::LintsInherited";

#[test]
fn the_scan_names_the_measure_like_the_measure_type() {
    use dacc_rules::Measure;
    let root = fixture("lints-kind", &[("r-x.rs", &rule(MEASURE, ""))]);
    let rules = scan_rules(&root).expect("a valid graph rule");
    assert_eq!(rules[0].measure_kind, Measure::LintsInherited.kind());
    assert_eq!(rules[0].measure_params, Measure::LintsInherited.params());
    assert_eq!(rules[0].measure_kind, "lints-inherited");
    assert_eq!(rules[0].measure_params, "");
}

/// Известный долг — путь манифеста члена и мера 1: скан держит запись как у остальных мер.
#[test]
fn a_manifest_entry_of_measure_one_is_kept() {
    let known = entry("crates/dacc-doc/Cargo.toml", "1", "w_split_gate");
    let root = fixture("lints-known", &[("r-x.rs", &rule(MEASURE, &known))]);
    let rules = scan_rules(&root).expect("a valid graph rule with debt");
    assert_eq!(rules[0].known[0].path, "crates/dacc-doc/Cargo.toml");
    assert_eq!(rules[0].known[0].measure, 1);
}

/// Мера члена — 0 или 1: запись на другое число отказ при чтении записи, до снимка и до
/// порождения проекций.
#[test]
fn a_known_measure_other_than_one_is_refused_with_the_file_and_the_path() {
    let known = entry("crates/dacc-doc/Cargo.toml", "2", "w_split_gate");
    assert_refused(
        "lints-two",
        &rule(MEASURE, &known),
        "crates/dacc-doc/Cargo.toml",
    );
}

#[test]
fn parameters_of_a_parameterless_graph_measure_are_refused() {
    let control = fixture("lints-ok", &[("r-x.rs", &rule(MEASURE, ""))]);
    assert!(scan_rules(&control).is_ok(), "the control record is valid");
    for (tag, measure, reason) in [
        (
            "lints-scope",
            "dacc_rules::Measure::LintsInherited { scope: &[\"src/**\"] }",
            "scope",
        ),
        (
            "lints-limit",
            "dacc_rules::Measure::LintsInherited { limit: 1 }",
            "limit",
        ),
    ] {
        assert_refused(tag, &rule(measure, ""), reason);
    }
}
