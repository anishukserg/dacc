//! Мера графа в `check_crate` (работа w-rule-lints-inherited, решение 68): граф рабочего
//! пространства судит скан реестра по снимку, а крейт видит только себя. Поэтому `check_crate`
//! правило с такой мерой не судит и записи долга по нему не считает файлами крейта: путь записи —
//! манифест члена, а не файл среди просканированных.
#![expect(
    clippy::items_after_statements,
    reason = "LINT-DEBT: 4 места на 2026-12-15"
)]

#[path = "support/fixture.rs"]
mod fixture;
use dacc_rules::{AllowEntry, Measure, MeasureBuf, Rule};
use fixture::Fixture;

/// Меры графа судит скан реестра по снимку рабочего пространства (решение 68), а не крейт: крейт
/// видит только себя. Остальные меры судит `check_crate`, и ни у одной из них `is_graph` не истинно.
#[test]
fn only_graph_measures_are_judged_by_the_registry_scan() {
    let others = [
        Measure::FileLines {
            limit: 500,
            test_limit: 500,
        },
        Measure::NoModRs,
        Measure::NoPartFiles,
        Measure::TestLocality,
        Measure::PubModCount { max: 22 },
        Measure::ForbiddenPattern {
            pattern: "Rc",
            scope: &["src/**"],
            production_only: true,
        },
        Measure::RequiredAttr {
            attr: "#![forbid(unsafe_code)]",
        },
        Measure::PatternInventory {
            pattern: "unsafe {",
            scope: &["src/**"],
            production_only: true,
            mode: "exact",
        },
    ];
    for m in others {
        assert!(!m.is_graph(), "{m:?}");
        assert!(!m.to_buf().expect("a valid sample").is_graph(), "{m:?}");
    }
    const EDGE: Measure = Measure::BannedEdges {
        from: "dacc-core",
        to: "dacc-cli",
        kinds: &[],
        reason: "the core stays below the tool",
    };
    const CYCLES: Measure = Measure::Acyclic {
        kinds: &["normal", "build"],
    };
    const SCRIPTS: Measure = Measure::BuildScripts {
        allowed: &["dacc-doc"],
    };
    for graph in [Measure::LintsInherited, EDGE, CYCLES, SCRIPTS] {
        assert!(graph.is_graph(), "{graph:?}");
        assert!(graph.to_buf().unwrap().is_graph(), "{graph:?}");
        assert_eq!(graph.scope(), None, "{graph:?}");
    }
    const _: () =
        assert!(Measure::LintsInherited.is_graph() && EDGE.is_graph() && CYCLES.is_graph());
}

/// Мера ребра в `check_crate`: ни вердикта, ни области — судит скан реестра по снимку.
#[test]
fn a_banned_edge_rule_is_not_judged_by_the_crate() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Crate.\n");
    let edge = MeasureBuf::BannedEdges {
        from: "a".to_owned(),
        to: "b".to_owned(),
        kinds: Vec::new(),
        reason: "why".to_owned(),
    };
    let verdict = f.check(&[rule("r-edge", edge)], &[]);
    assert!(verdict.is_ok(), "{}", verdict.render());
    assert!(verdict.scope_files.is_empty(), "{:?}", verdict.scope_files);
}

fn rule(id: &str, measure: MeasureBuf) -> Rule {
    Rule::new(id, measure)
}

fn allow(rule: &str, path: &str, count: usize) -> AllowEntry {
    AllowEntry {
        rule: rule.to_owned(),
        path: path.to_owned(),
        measure: count,
        discharge: "w-lints".to_owned(),
    }
}

/// Атака на пропуск: правило графа с записью долга на манифест не даёт крейту ни одной ошибки.
/// Без пропуска запись называлась бы файлом, которого нет среди просканированных.
#[test]
fn a_graph_rule_and_its_manifest_debt_are_not_judged_by_the_crate() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Crate.\n");
    let rules = [rule("r-lints", MeasureBuf::LintsInherited)];
    let verdict = f.check(&rules, &[allow("r-lints", "Cargo.toml", 1)]);
    assert!(verdict.is_ok(), "{}", verdict.render());
    assert!(verdict.scope_files.is_empty(), "{:?}", verdict.scope_files);
}

/// Контроль: пропуск касается только правила графа. Другое правило тех же входов судится, а его
/// запись на несуществующий файл остаётся ошибкой.
#[test]
fn the_skip_is_per_rule_and_other_rules_still_judge_the_crate() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Crate.\nfn a() {}\nfn b() {}\n");
    let rules = [
        rule("r-lints", MeasureBuf::LintsInherited),
        rule(
            "r-size",
            MeasureBuf::FileLines {
                limit: 1,
                test_limit: 1,
            },
        ),
    ];
    let verdict = f.check(
        &rules,
        &[
            allow("r-lints", "Cargo.toml", 1),
            allow("r-size", "src/gone.rs", 9),
        ],
    );
    let text = verdict.render();
    assert!(text.contains("src/lib.rs: r-size:"), "{text}");
    assert!(text.contains("src/gone.rs: r-size:"), "{text}");
    assert!(!text.contains("r-lints"), "{text}");
}

/// Запись долга на правило, которого в наборе нет, остаётся ошибкой и для имени правила графа.
#[test]
fn an_allow_entry_for_an_unknown_rule_is_still_refused() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Crate.\n");
    let rules = [rule("r-lints", MeasureBuf::LintsInherited)];
    let verdict = f.check(&rules, &[allow("r-other", "Cargo.toml", 1)]);
    assert!(
        verdict
            .render()
            .contains("Cargo.toml: r-other: allow entry names an unknown rule"),
        "{}",
        verdict.render()
    );
}
