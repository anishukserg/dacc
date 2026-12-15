//! Мера `BannedEdges` в сборке реестра (работа w-rule-banned-edges, решение 68): ребро зависимости
//! члена `from` от члена `to` снимка запрещено, заданных видов или любого. Граф судит компилятор:
//! скан порождает утверждение на каждое ребро снимка между этими членами, и запрещённое ребро роняет
//! сборку реестра ошибкой E0080, чьё сообщение называет правило, ребро, его вид и причину.
//!
//! Первая группа — настоящие сборки крейта-фикстуры (красное и зелёное), вторая — отказы скана
//! без компиляции.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]

#[path = "support/registry_build.rs"]
mod registry_build;
use registry_build::{cargo_build, emit, fixture, line, rule, stderr, HEADER};

const GROUP: &str = "dacc-scan-graph-edges";
const REASON: &str = "the base stays below the rest";

/// Три члена: `beta-two` зависит от `alpha` обычной зависимостью, `gamma` — от `alpha` dev, от
/// `beta-two` обычной и build.
fn snapshot() -> String {
    format!(
        "{HEADER}{}{}{}",
        line("alpha", "crates/alpha", "workspace", "no", ""),
        line(
            "beta-two",
            "crates/beta-two",
            "workspace",
            "no",
            "alpha:normal"
        ),
        line(
            "gamma",
            "crates/gamma",
            "workspace",
            "no",
            "alpha:dev,beta-two:normal,beta-two:build"
        ),
    )
}

/// Мера `BannedEdges` записью: `kinds` — перечень видов, пустой — все.
fn banned(from: &str, to: &str, kinds: &[&str]) -> String {
    let list: Vec<String> = kinds.iter().map(|kind| format!("{kind:?}")).collect();
    format!(
        "dacc_rules::Measure::BannedEdges {{ from: {from:?}, to: {to:?}, kinds: &[{}], reason: {REASON:?} }}",
        list.join(", ")
    )
}

fn build(tag: &str, measure: &str) -> (bool, String) {
    let root = fixture(
        GROUP,
        tag,
        Some(&snapshot()),
        &[("r-ban.rs", rule("r-ban", measure, &[]))],
    );
    let built = cargo_build(GROUP, &root);
    (built.status.success(), stderr(&built))
}

// --- сборка: красное и зелёное ---

/// Контроль: запрещено ребро, которого в снимке нет (`alpha` ни от кого не зависит) — реестр
/// собирается. Запрещено ребро, а не пара членов.
#[test]
fn a_ban_on_an_edge_the_snapshot_does_not_have_builds() {
    let (ok, text) = build("absent", &banned("alpha", "beta-two", &[]));
    assert!(ok, "реестр без запрещённого ребра не собрался:\n{text}");
}

/// Атака: ребро запрещено — сборка падает, сообщение называет правило, ребро, вид и причину.
#[test]
fn a_banned_edge_breaks_the_registry_build_naming_the_edge_the_kind_and_the_reason() {
    let (ok, text) = build("banned", &banned("beta-two", "alpha", &[]));
    assert!(!ok, "реестр с запрещённым ребром собрался");
    for needle in [
        "E0080",
        "the rule r-ban",
        "the normal dependency beta-two -> alpha",
        REASON,
        "crates/beta-two/Cargo.toml",
    ] {
        assert!(text.contains(needle), "нет «{needle}»:\n{text}");
    }
    // Другие рёбра снимка не названы.
    assert!(!text.contains("gamma -> alpha"), "{text}");
}

/// Перечень видов сужает запрет: ребро `gamma -> alpha` — dev, и запрет обычной зависимости его
/// не касается, а запрет dev — касается.
#[test]
fn the_kinds_narrow_the_ban_to_the_listed_kinds() {
    let (ok, text) = build("kind-free", &banned("gamma", "alpha", &["normal", "build"]));
    assert!(ok, "запрет других видов уронил сборку:\n{text}");
    let (ok, text) = build("kind-hit", &banned("gamma", "alpha", &["dev"]));
    assert!(!ok, "запрет dev не поймал dev-ребро");
    assert!(text.contains("the dev dependency gamma -> alpha"), "{text}");
}

/// Член зависит от другого в двух видах: запрет без перечня называет оба ребра, а перечень — одно.
#[test]
fn every_banned_kind_of_the_pair_is_named() {
    let (ok, text) = build("two-kinds", &banned("gamma", "beta-two", &[]));
    assert!(!ok);
    assert!(
        text.contains("the normal dependency gamma -> beta-two"),
        "{text}"
    );
    assert!(
        text.contains("the build dependency gamma -> beta-two"),
        "{text}"
    );
    let (ok, text) = build("one-kind", &banned("gamma", "beta-two", &["build"]));
    assert!(!ok);
    assert!(
        text.contains("the build dependency gamma -> beta-two"),
        "{text}"
    );
    assert!(
        !text.contains("the normal dependency gamma -> beta-two"),
        "{text}"
    );
}

// --- отказы скана ---

fn refused(
    tag: &str,
    snapshot: Option<&str>,
    measure: &str,
    known: &[(&str, usize)],
    needles: &[&str],
) {
    let root = fixture(
        GROUP,
        tag,
        snapshot,
        &[("r-ban.rs", rule("r-ban", measure, known))],
    );
    let error = emit(&root).expect_err(tag).to_string();
    for needle in needles {
        assert!(error.contains(needle), "{tag}: нет «{needle}»: {error}");
    }
}

/// Запрет на члена, которого в снимке нет, ничего не запрещает и опечатку не отличить от запрета:
/// отказ называет член и снимок.
#[test]
fn a_member_that_is_not_in_the_snapshot_is_refused() {
    let snapshot = snapshot();
    refused(
        "from-ghost",
        Some(&snapshot),
        &banned("ghost", "alpha", &[]),
        &[],
        &["r-ban.rs", "`ghost`", "not a member", "workspace.tsv"],
    );
    refused(
        "to-ghost",
        Some(&snapshot),
        &banned("beta-two", "ghost", &[]),
        &[],
        &["r-ban.rs", "`ghost`", "not a member"],
    );
}

/// У запрета ребра нет известного долга: ребро убирают или правило ослабляют ручкой.
#[test]
fn a_banned_edge_rule_has_no_known_debt() {
    let snapshot = snapshot();
    refused(
        "debt",
        Some(&snapshot),
        &banned("beta-two", "alpha", &[]),
        &[("crates/beta-two/Cargo.toml", 1)],
        &["r-ban.rs", "known debt", "remove the dependency"],
    );
}

#[test]
fn a_banned_edge_rule_without_a_snapshot_is_refused_with_the_fix() {
    refused(
        "no-snapshot",
        None,
        &banned("beta-two", "alpha", &[]),
        &[],
        &["r-ban.rs", "workspace.tsv", "cargo dacc emit workspace"],
    );
}

/// Порождённые утверждения: по одному на ребро снимка между членами правила, с видом ребра.
#[test]
fn the_scan_emits_one_assertion_per_edge_between_the_two_members() {
    let snapshot = snapshot();
    let root = fixture(
        GROUP,
        "emitted",
        Some(&snapshot),
        &[(
            "r-ban.rs",
            rule("r-ban", &banned("gamma", "beta-two", &["build"]), &[]),
        )],
    );
    let plan = emit(&root).expect("правило ребра принято");
    let judged = |kind: &str| {
        format!(
            "dacc_work::edge_not_banned(&r_ban::RULE, \"gamma\", \"beta-two\", dacc_work::DepKind::{kind})"
        )
    };
    // Судья получает все рёбра пары, а запрещает ли их вид, решает запись правила.
    assert!(plan.contains(&judged("Normal")), "{plan}");
    assert!(plan.contains(&judged("Build")), "{plan}");
    assert!(!plan.contains("\"gamma\", \"alpha\""), "{plan}");
    for (number, line) in plan.lines().enumerate() {
        assert!(
            !(line.trim_start().starts_with("//") && line.contains("const _")),
            "{number}: проверка проглочена комментарием: {line}"
        );
    }
}
