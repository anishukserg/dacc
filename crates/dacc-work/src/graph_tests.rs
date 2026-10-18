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
        members: &[],
        scope: &[],
        tests: &[],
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
        members: &[],
        scope: &[],
        tests: &[],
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
        members: &[],
        scope: &[],
        tests: &[],
    };
    const _: () = assert!(edge_not_banned(&RULE, "a", "b", DepKind::Normal));
    const _: () = assert!(edge_not_banned(&RULE, "b", "a", DepKind::Dev));
    assert_eq!(DepKind::Build.name(), "build");
}

// --- Acyclic ---

fn cycle_rule(kinds: &'static [&'static str]) -> Rule {
    rule(Measure::Acyclic { kinds }, &[])
}

type Edge = (&'static str, &'static str, DepKind);

/// Граф из именованных членов и рёбер; `kinds` — виды проверки.
fn acyclic<const N: usize, const E: usize>(
    kinds: &'static [&'static str],
    members: [&'static str; N],
    edges: [Edge; E],
) -> bool {
    graph_is_acyclic(&cycle_rule(kinds), &members, &edges)
}

const NORM: DepKind = DepKind::Normal;
const BLD: DepKind = DepKind::Build;
const DEV: DepKind = DepKind::Dev;

#[test]
fn a_chain_and_a_diamond_have_no_cycle() {
    assert!(acyclic(
        &[],
        ["a", "b", "c"],
        [("a", "b", NORM), ("b", "c", NORM)]
    ));
    assert!(acyclic(
        &[],
        ["a", "b", "c", "d"],
        [
            ("a", "b", NORM),
            ("a", "c", NORM),
            ("b", "d", NORM),
            ("c", "d", BLD)
        ]
    ));
    // Ребро в обе стороны между разными парами — не цикл, пока не замкнулось.
    assert!(acyclic(
        &[],
        ["a", "b", "c"],
        [("a", "b", NORM), ("a", "c", NORM), ("b", "c", NORM)]
    ));
}

#[test]
fn members_without_edges_are_acyclic() {
    assert!(acyclic(&[], ["a", "b"], []));
}

#[test]
fn a_cycle_of_any_length_is_found() {
    assert!(!acyclic(
        &[],
        ["a", "b"],
        [("a", "b", NORM), ("b", "a", NORM)]
    ));
    assert!(!acyclic(
        &[],
        ["a", "b", "c"],
        [("a", "b", NORM), ("b", "c", NORM), ("c", "a", NORM)]
    ));
    // Тот же цикл, перечисленный начиная с другого члена и в другом порядке рёбер.
    assert!(!acyclic(
        &[],
        ["c", "a", "b"],
        [("c", "a", NORM), ("b", "c", NORM), ("a", "b", NORM)]
    ));
}

/// Цикл не в той части графа, откуда начинается обход: изолированный первый член его не прячет.
#[test]
fn a_cycle_away_from_the_first_member_is_found() {
    assert!(!acyclic(
        &[],
        ["a", "b", "c", "d"],
        [("b", "c", NORM), ("c", "d", NORM), ("d", "b", NORM)]
    ));
}

/// Член, замкнутый на себя, — цикл.
#[test]
fn an_edge_from_a_member_to_itself_is_a_cycle() {
    assert!(!acyclic(&[], ["a", "b"], [("a", "a", NORM)]));
}

/// Пара членов, связанных двумя видами, — одно ребро графа, а не два.
#[test]
fn two_kinds_between_one_pair_are_one_edge() {
    assert!(acyclic(
        &[],
        ["a", "b"],
        [("a", "b", NORM), ("a", "b", BLD)]
    ));
    assert!(!acyclic(
        &[],
        ["a", "b"],
        [("a", "b", NORM), ("a", "b", BLD), ("b", "a", DEV)]
    ));
}

/// Граф судится рёбрами названных видов: цикл, замкнутый исключённым видом, не виден; пустой
/// перечень — все виды.
#[test]
fn only_the_named_kinds_make_the_graph() {
    let members = ["a", "b", "c"];
    let edges = [("a", "b", NORM), ("b", "c", BLD), ("c", "a", DEV)];
    assert!(acyclic(&["normal", "build"], members, edges));
    assert!(acyclic(&["dev"], members, edges));
    assert!(acyclic(&["normal"], members, edges));
    assert!(!acyclic(&[], members, edges));
    assert!(!acyclic(&["normal", "build", "dev"], members, edges));
    assert!(!acyclic(&["dev", "build", "normal"], members, edges));
}

/// Закрытое суждение: ребро к члену, которого нет в списке, не оправдывается — граф, о котором не
/// всё известно, не судят зелёным.
#[test]
fn an_edge_to_an_unknown_member_is_refused() {
    assert!(!acyclic(&[], ["a", "b"], [("a", "ghost", NORM)]));
    assert!(!acyclic(&[], ["a", "b"], [("ghost", "b", NORM)]));
    assert!(!acyclic(&["dev"], ["a", "b"], [("a", "ghost", NORM)]));
}

/// Правило с мерой другого вида не оправдывает граф.
#[test]
fn a_rule_of_another_measure_judges_no_graph() {
    let other = rule(Measure::LintsInherited, &[]);
    assert!(!graph_is_acyclic(&other, &["a", "b"], &[("a", "b", NORM)]));
}

#[test]
fn the_cycle_judgement_is_a_const_function() {
    static RULE: Rule = Rule {
        id: "r-acyclic",
        origin: AdrRef::__from_scan("adr-2026-068"),
        measure: Measure::Acyclic { kinds: &["normal"] },
        known: &[],
        inventory: &[],
        members: &[],
        scope: &[],
        tests: &[],
    };
    const _: () = assert!(graph_is_acyclic(
        &RULE,
        &["a", "b"],
        &[("a", "b", DepKind::Normal), ("b", "a", DepKind::Dev)]
    ));
    const _: () = assert!(!graph_is_acyclic(
        &RULE,
        &["a", "b"],
        &[("a", "b", DepKind::Normal), ("b", "a", DepKind::Normal)]
    ));
}

// --- BuildScripts ---

fn scripts_rule(allowed: &'static [&'static str]) -> Rule {
    rule(Measure::BuildScripts { allowed }, &[])
}

/// Член без build-скрипта правило не касается; с build-скриптом он должен быть назван в перечне.
#[test]
fn a_build_script_is_allowed_only_to_a_named_member() {
    let rule = scripts_rule(&["dacc-doc", "demo-doc"]);
    assert!(build_script_allowed(&rule, "dacc-doc", true));
    assert!(build_script_allowed(&rule, "demo-doc", true));
    assert!(!build_script_allowed(&rule, "dacc-cli", true));
    // Без build-скрипта нарушать нечего, назван член или нет.
    assert!(build_script_allowed(&rule, "dacc-cli", false));
    assert!(build_script_allowed(&rule, "dacc-doc", false));
}

/// Имя сравнивается целиком, а не по префиксу или вхождению.
#[test]
fn the_name_is_compared_whole() {
    let rule = scripts_rule(&["dacc-doc"]);
    for name in ["dacc", "dacc-doc2", "dacc-do", "Dacc-doc", "xdacc-doc", ""] {
        assert!(!build_script_allowed(&rule, name, true), "{name:?}");
    }
}

/// Пустой перечень — build-скриптов нет ни у кого.
#[test]
fn an_empty_list_allows_no_build_script() {
    let rule = scripts_rule(&[]);
    assert!(!build_script_allowed(&rule, "dacc-doc", true));
    assert!(build_script_allowed(&rule, "dacc-doc", false));
}

/// Двусторонний храповик: разрешение члену без build-скрипта устарело; разрешение члену, у которого
/// он есть, и отсутствие разрешения — не устарели.
#[test]
fn an_allowance_for_a_member_without_a_script_is_stale() {
    let rule = scripts_rule(&["dacc-doc"]);
    assert!(!build_allowance_needed(&rule, "dacc-doc", false));
    assert!(build_allowance_needed(&rule, "dacc-doc", true));
    assert!(build_allowance_needed(&rule, "dacc-cli", false));
    assert!(build_allowance_needed(&rule, "dacc-cli", true));
}

/// Закрытое суждение: правило с мерой другого вида не оправдывает никого.
#[test]
fn a_rule_of_another_measure_judges_no_build_script() {
    let other = rule(Measure::LintsInherited, &[]);
    for has in [true, false] {
        assert!(!build_script_allowed(&other, "dacc-doc", has));
        assert!(!build_allowance_needed(&other, "dacc-doc", has));
    }
}

#[test]
fn the_build_script_judgement_is_a_const_function() {
    static RULE: Rule = Rule {
        id: "r-scripts",
        origin: AdrRef::__from_scan("adr-2026-068"),
        measure: Measure::BuildScripts {
            allowed: &["dacc-doc"],
        },
        known: &[],
        inventory: &[],
        members: &[],
        scope: &[],
        tests: &[],
    };
    const _: () = assert!(build_script_allowed(&RULE, "dacc-doc", true));
    const _: () = assert!(build_script_allowed(&RULE, "dacc-cli", false));
    const _: () = assert!(build_allowance_needed(&RULE, "dacc-doc", true));
}
