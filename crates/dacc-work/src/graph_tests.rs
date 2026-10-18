//! Тесты фактов графа: суждение LintsInherited о члене снимка вычисляется в `const`-контексте.

use super::*;
use crate::{DebtDischarge, Known, Rule};
use dacc_core::{AdrRef, WorkRef};
use dacc_rules::Measure;

const MANIFEST: &str = "crates/a/Cargo.toml";
const OTHER: &str = "crates/b/Cargo.toml";

const fn known(path: &'static str, measure: usize) -> Known {
    Known {
        path,
        measure,
        discharge: DebtDischarge::ByWork(WorkRef::__from_scan("w-lints")),
    }
}

fn rule(measure: Measure, known: &'static [Known]) -> Rule {
    Rule {
        id: "r-lints",
        origin: AdrRef::__from_scan("adr-2026-068"),
        measure,
        known,
        inventory: &[],
    }
}

fn lints_rule(known: &'static [Known]) -> Rule {
    rule(Measure::LintsInherited, known)
}

#[test]
fn a_member_that_inherits_the_workspace_lints_complies() {
    assert!(lints_inherited_or_known(
        &lints_rule(&[]),
        MANIFEST,
        Lints::Workspace
    ));
}

#[test]
fn an_own_or_missing_table_is_a_violation_unless_the_manifest_is_recorded() {
    static RECORDED: [Known; 1] = [known(MANIFEST, 1)];
    for lints in [Lints::Own, Lints::Absent] {
        assert!(!lints_inherited_or_known(&lints_rule(&[]), MANIFEST, lints));
        assert!(lints_inherited_or_known(
            &lints_rule(&RECORDED),
            MANIFEST,
            lints
        ));
    }
}

/// Запись другого члена не оправдывает этого, а запись не на единицу не считается долгом члена.
#[test]
fn only_the_exact_record_of_the_member_excuses_a_violation() {
    static OTHER_MEMBER: [Known; 1] = [known(OTHER, 1)];
    static TWO: [Known; 1] = [known(MANIFEST, 2)];
    assert!(!lints_inherited_or_known(
        &lints_rule(&OTHER_MEMBER),
        MANIFEST,
        Lints::Own
    ));
    assert!(!lints_inherited_or_known(
        &lints_rule(&TWO),
        MANIFEST,
        Lints::Own
    ));
}

/// Двусторонний храповик: запись на члена, который уже наследует линты, устарела.
#[test]
fn a_record_for_a_member_that_now_inherits_is_stale() {
    static RECORDED: [Known; 1] = [known(MANIFEST, 1)];
    static TWO: [Known; 1] = [known(MANIFEST, 2)];
    let recorded = lints_rule(&RECORDED);
    assert!(!lints_known_still_needed(
        &recorded,
        MANIFEST,
        Lints::Workspace
    ));
    assert!(!lints_known_still_needed(
        &lints_rule(&TWO),
        MANIFEST,
        Lints::Workspace
    ));
    for lints in [Lints::Own, Lints::Absent] {
        assert!(lints_known_still_needed(&recorded, MANIFEST, lints));
    }
    // Записи другого члена и пустого списка не делают чужую запись устаревшей.
    assert!(lints_known_still_needed(&recorded, OTHER, Lints::Workspace));
    assert!(lints_known_still_needed(
        &lints_rule(&[]),
        MANIFEST,
        Lints::Workspace
    ));
}

/// Закрытое суждение: правило с другой мерой ничего не оправдывает и ничего не считает.
#[test]
fn a_rule_of_another_measure_judges_nothing() {
    static RECORDED: [Known; 1] = [known(MANIFEST, 1)];
    let other = rule(Measure::NoModRs, &RECORDED);
    for lints in [Lints::Workspace, Lints::Own, Lints::Absent] {
        assert!(!lints_inherited_or_known(&other, MANIFEST, lints));
        assert!(!lints_known_still_needed(&other, MANIFEST, lints));
    }
}

#[test]
fn the_judgement_is_a_const_function() {
    static RULE: Rule = Rule {
        id: "r-lints",
        origin: AdrRef::__from_scan("adr-2026-068"),
        measure: Measure::LintsInherited,
        known: &[],
        inventory: &[],
    };
    // Утверждение того же вида, что порождает скан: вычисляет компилятор, а не тест.
    const _: () = assert!(lints_inherited_or_known(&RULE, MANIFEST, Lints::Workspace));
    const _: () = assert!(lints_known_still_needed(&RULE, MANIFEST, Lints::Own));
}

// --- BannedEdges ---

fn edge_rule(kinds: &'static [&'static str]) -> Rule {
    rule(
        Measure::BannedEdges {
            from: "dacc-core",
            to: "dacc-cli",
            kinds,
            reason: "the core stays below the tool",
        },
        &[],
    )
}

const KINDS: [DepKind; 3] = [DepKind::Normal, DepKind::Build, DepKind::Dev];

/// Пустой список видов запрещает ребро любого вида.
#[test]
fn without_kinds_the_edge_is_banned_in_every_kind() {
    for kind in KINDS {
        assert!(
            !edge_not_banned(&edge_rule(&[]), "dacc-core", "dacc-cli", kind),
            "{kind:?}"
        );
    }
}

/// С перечнем видов запрещены только названные; остальные виды того же ребра разрешены.
#[test]
fn with_kinds_only_the_listed_kinds_are_banned() {
    let rule = edge_rule(&["dev", "build"]);
    assert!(edge_not_banned(
        &rule,
        "dacc-core",
        "dacc-cli",
        DepKind::Normal
    ));
    assert!(!edge_not_banned(
        &rule,
        "dacc-core",
        "dacc-cli",
        DepKind::Build
    ));
    assert!(!edge_not_banned(
        &rule,
        "dacc-core",
        "dacc-cli",
        DepKind::Dev
    ));
}

/// Запрещено ребро, а не член: другая пара, и обратное направление той же пары, разрешены.
#[test]
fn another_pair_and_the_opposite_direction_are_not_banned() {
    let rule = edge_rule(&[]);
    for (from, to) in [
        ("dacc-core", "dacc-work"),
        ("dacc-scan", "dacc-cli"),
        ("dacc-cli", "dacc-core"),
        ("dacc-cor", "dacc-cli"),
        ("dacc-core", "dacc-cli2"),
    ] {
        assert!(
            edge_not_banned(&rule, from, to, DepKind::Normal),
            "{from} -> {to}"
        );
    }
}

/// Закрытое суждение: правило с мерой другого вида не разрешает ни одного ребра.
#[test]
fn a_rule_of_another_measure_judges_no_edge() {
    let other = rule(Measure::LintsInherited, &[]);
    for kind in KINDS {
        assert!(!edge_not_banned(&other, "dacc-core", "dacc-work", kind));
    }
}

#[test]
fn the_edge_judgement_is_a_const_function() {
    static RULE: Rule = Rule {
        id: "r-edge",
        origin: AdrRef::__from_scan("adr-2026-068"),
        measure: Measure::BannedEdges {
            from: "a",
            to: "b",
            kinds: &["dev"],
            reason: "why",
        },
        known: &[],
        inventory: &[],
    };
    const _: () = assert!(edge_not_banned(&RULE, "a", "b", DepKind::Normal));
    const _: () = assert!(edge_not_banned(&RULE, "b", "a", DepKind::Dev));
    assert_eq!(DepKind::Build.name(), "build");
}
