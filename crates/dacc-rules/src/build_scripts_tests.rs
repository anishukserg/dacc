//! Тесты меры `BuildScripts`: параметр `allowed`, его отказы по имени и что в изменении меры
//! ослабляет правило (решение 68).

use crate::MeasureBuf;

fn scripts(allowed: &str) -> Result<MeasureBuf, String> {
    MeasureBuf::parse("build-scripts", &format!("allowed={allowed}"))
}

fn ok(allowed: &str) -> MeasureBuf {
    scripts(allowed).unwrap_or_else(|e| panic!("{allowed}: {e}"))
}

fn knobs(old: &MeasureBuf, new: &MeasureBuf) -> Vec<String> {
    old.loosened_by(new)
        .into_iter()
        .map(|l| format!("{}: {}", l.knob, l.detail))
        .collect()
}

#[test]
fn the_measure_has_one_parameter_and_no_scope() {
    let measure = ok("dacc-doc;demo-doc");
    assert_eq!(measure.kind(), "build-scripts");
    assert_eq!(measure.params(), "allowed=dacc-doc;demo-doc");
    assert_eq!(measure.scope(), None);
    assert!(measure.is_graph());
    assert_eq!(
        MeasureBuf::parse("build-scripts", &measure.params()),
        Ok(measure)
    );
    for params in ["", "allowed=a,extra=1", "members=a", "allowed=a,allowed=b"] {
        assert!(
            MeasureBuf::parse("build-scripts", params).is_err(),
            "{params}"
        );
    }
}

/// Пустой перечень законен: build-скриптов нет ни у кого. Это самое строгое правило меры.
#[test]
fn an_empty_list_allows_no_build_script_at_all() {
    assert_eq!(ok("").params(), "allowed=");
    assert!(scripts("a").is_ok());
}

/// Член называется именем пакета, и повтор — отказ; отказ называет параметр и имя.
#[test]
fn the_allowed_members_are_distinct_package_names() {
    for (allowed, needle) in [
        ("a b", "`a b` is not a package name"),
        ("a;b/c", "`b/c` is not a package name"),
        ("9a", "`9a` is not a package name"),
        ("a:dev", "`a:dev` is not a package name"),
        ("a;a", "member `a` is listed twice"),
        ("a;b;a", "member `a` is listed twice"),
    ] {
        let error = scripts(allowed).unwrap_err();
        assert!(error.contains("parameter `allowed`"), "{allowed}: {error}");
        assert!(error.contains(needle), "{allowed}: {error}");
    }
}

/// Новое имя в перечне — ослабление: у этого члена build-скрипт теперь можно. Ручка называет имя,
/// по одной на каждое добавленное; убрать имя и переставить имена — строже или то же самое.
#[test]
fn adding_an_allowed_member_is_a_loosening_and_removing_one_is_not() {
    let old = ok("dacc-doc");
    assert_eq!(
        knobs(&old, &ok("dacc-doc;demo-doc")),
        ["allowed widened: added `demo-doc`"]
    );
    assert_eq!(
        knobs(&old, &ok("dacc-doc;demo-doc;tool")),
        [
            "allowed widened: added `demo-doc`",
            "allowed widened: added `tool`"
        ]
    );
    // Другое имя вместо прежнего — новое имя добавлено.
    assert_eq!(
        knobs(&old, &ok("demo-doc")),
        ["allowed widened: added `demo-doc`"]
    );
    assert_eq!(
        knobs(&ok(""), &ok("dacc-doc")),
        ["allowed widened: added `dacc-doc`"]
    );
    assert!(knobs(&ok("dacc-doc;demo-doc"), &old).is_empty());
    assert!(knobs(&old, &ok("")).is_empty());
    assert!(knobs(&ok("dacc-doc;demo-doc"), &ok("demo-doc;dacc-doc")).is_empty());
}

#[test]
fn a_build_scripts_rule_and_another_measure_are_different_measures() {
    let scripts = ok("a");
    let cycles = MeasureBuf::parse("acyclic", "kinds=").unwrap();
    assert_eq!(
        knobs(&scripts, &cycles),
        ["measure changed: build-scripts -> acyclic"]
    );
    assert_eq!(
        knobs(&cycles, &scripts),
        ["measure changed: acyclic -> build-scripts"]
    );
}
