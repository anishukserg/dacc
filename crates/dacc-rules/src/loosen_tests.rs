//! Тесты `loosened_by`: что в изменении меры ослабляет правило, а что только ужесточает.

use crate::MeasureBuf;

fn measure(kind: &str, params: &str) -> MeasureBuf {
    MeasureBuf::parse(kind, params).unwrap_or_else(|e| panic!("{kind} {params}: {e}"))
}

fn forbidden(pattern: &str, scope: &str, production_only: bool) -> MeasureBuf {
    measure(
        "forbidden-pattern",
        &format!("pattern={pattern},scope={scope},production_only={production_only}"),
    )
}

/// Названные ручки как пары «ручка: подробность».
fn knobs(old: &MeasureBuf, new: &MeasureBuf) -> Vec<String> {
    old.loosened_by(new)
        .into_iter()
        .map(|l| format!("{}: {}", l.knob, l.detail))
        .collect()
}

#[test]
fn a_raised_number_is_a_loosening_and_a_lowered_one_is_not() {
    let old = measure("file-lines", "limit=500,test_limit=1000");
    assert_eq!(
        knobs(&old, &measure("file-lines", "limit=600,test_limit=1000")),
        ["limit raised: limit 500 -> 600"]
    );
    assert_eq!(
        knobs(&old, &measure("file-lines", "limit=600,test_limit=1200")),
        [
            "limit raised: limit 500 -> 600",
            "limit raised: test_limit 1000 -> 1200"
        ]
    );
    assert!(knobs(&old, &measure("file-lines", "limit=400,test_limit=1000")).is_empty());
    assert!(knobs(&old, &old).is_empty());
    assert_eq!(
        knobs(
            &measure("pub-mod-count", "max=22"),
            &measure("pub-mod-count", "max=23")
        ),
        ["limit raised: max 22 -> 23"]
    );
}

#[test]
fn a_change_of_kind_is_a_loosening() {
    assert_eq!(
        knobs(
            &measure("file-lines", "limit=5,test_limit=5"),
            &measure("no-mod-rs", "")
        ),
        ["measure changed: file-lines -> no-mod-rs"]
    );
    assert!(knobs(&measure("no-mod-rs", ""), &measure("no-mod-rs", "")).is_empty());
}

#[test]
fn a_pattern_that_is_not_a_part_of_the_old_one_is_a_loosening() {
    let old = forbidden("std::env::var", "src/**", true);
    assert_eq!(
        knobs(&old, &forbidden("std::env::var_os", "src/**", true)),
        ["pattern changed: `std::env::var` -> `std::env::var_os`"]
    );
    assert_eq!(
        knobs(&old, &forbidden("std::env::var::x", "src/**", true)),
        ["pattern changed: `std::env::var` -> `std::env::var::x`"]
    );
    // Короче или то же самое — строже или равно.
    for stricter in ["env::var", "std::env", "var", "std :: env :: var"] {
        assert!(
            knobs(&old, &forbidden(stricter, "src/**", true)).is_empty(),
            "{stricter}"
        );
    }
}

#[test]
fn a_wider_scope_is_a_loosening_and_a_narrower_one_is_not() {
    let old = forbidden("Rc", "src/query/**;!src/query/gen/**", true);
    assert_eq!(
        knobs(
            &old,
            &forbidden("Rc", "src/query/**;src/engine/**;!src/query/gen/**", true)
        ),
        ["scope widened: added `src/engine/**`"]
    );
    assert_eq!(
        knobs(&old, &forbidden("Rc", "src/query/**", true)),
        ["scope widened: removed the exclusion `src/query/gen/**`"]
    );
    assert!(knobs(
        &old,
        &forbidden("Rc", "src/query/**;!src/query/gen/**;!src/query/x/**", true)
    )
    .is_empty());
    // Сужение, записанное другим шаблоном, консервативно считается новым шаблоном.
    assert_eq!(
        knobs(
            &old,
            &forbidden("Rc", "src/query/exec/**;!src/query/gen/**", true)
        ),
        ["scope widened: added `src/query/exec/**`"]
    );
    let two = forbidden("Rc", "src/a/**;src/b/**", true);
    assert!(knobs(&two, &forbidden("Rc", "src/a/**", true)).is_empty());
}

#[test]
fn turning_production_only_on_is_a_loosening_and_turning_it_off_is_not() {
    let strict = forbidden("Rc", "src/**", false);
    let lax = forbidden("Rc", "src/**", true);
    assert_eq!(
        knobs(&strict, &lax),
        ["production_only enabled: false -> true"]
    );
    assert!(knobs(&lax, &strict).is_empty());
}

#[test]
fn every_loosened_parameter_is_named_in_one_call() {
    let old = forbidden("std::env::var", "src/query/**", false);
    let new = forbidden("env_var", "src/**", true);
    let names: Vec<String> = old
        .loosened_by(&new)
        .into_iter()
        .map(|l| l.knob.to_owned())
        .collect();
    assert_eq!(
        names,
        [
            "pattern changed",
            "scope widened",
            "production_only enabled"
        ]
    );
}
