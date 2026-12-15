//! Мера `LintsInherited` в сборке реестра (работа w-rule-lints-inherited, решение 68): у каждого
//! члена снимка `lints=workspace`. Граф судит компилятор: скан порождает на члена утверждение
//! `const _: () = assert!(…)`, и нарушение роняет сборку реестра ошибкой E0080, чьё сообщение
//! называет член и правило. Известный долг — манифест члена с мерой 1, храповик двусторонний.
//!
//! Первая группа — настоящие сборки крейта-фикстуры (красное и зелёное), вторая — отказы скана
//! без компиляции.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]

#[path = "support/registry_build.rs"]
mod registry_build;
use registry_build::{cargo_build, emit, fixture, line, rule, stderr, HEADER};

const GROUP: &str = "dacc-scan-graph-lints";
const MEASURE: &str = "dacc_rules::Measure::LintsInherited";

/// Снимок из двух членов: `alpha` и `beta-two`, у каждого свои линты `lints`.
fn snapshot(alpha: &str, beta: &str) -> String {
    format!(
        "{HEADER}{}{}",
        line("alpha", "crates/alpha", alpha, "no", ""),
        line("beta-two", "crates/beta-two", beta, "no", "alpha:normal"),
    )
}

fn build(tag: &str, snapshot: &str, known: &[(&str, usize)]) -> (bool, String) {
    let root = fixture(
        GROUP,
        tag,
        Some(snapshot),
        &[("r-lints.rs", rule("r-lints", MEASURE, known))],
    );
    let built = cargo_build(GROUP, &root);
    (built.status.success(), stderr(&built))
}

// --- сборка: красное и зелёное ---

/// Контроль: оба члена наследуют линты — реестр собирается.
#[test]
fn a_registry_whose_members_all_inherit_the_workspace_lints_builds() {
    let (ok, text) = build("clean", &snapshot("workspace", "workspace"), &[]);
    assert!(ok, "чистый снимок не собрался:\n{text}");
}

/// Атака: у члена свои линты, записи долга нет — сборка падает, сообщение называет член, правило
/// и манифест, а исправный член не упомянут.
#[test]
fn a_member_with_its_own_lints_breaks_the_registry_build_naming_the_member() {
    let (ok, text) = build("own", &snapshot("workspace", "own"), &[]);
    assert!(!ok, "реестр с членом со своими линтами собрался");
    for needle in [
        "E0080",
        "the rule r-lints",
        "the member beta-two",
        "lints=own",
        "crates/beta-two/Cargo.toml",
    ] {
        assert!(text.contains(needle), "нет «{needle}»:\n{text}");
    }
    assert!(!text.contains("the member alpha"), "{text}");
}

/// Атака: у члена нет таблицы линтов вовсе — сообщение называет `lints=none`.
#[test]
fn a_member_without_a_lints_table_is_named_with_lints_none() {
    let (ok, text) = build("none", &snapshot("none", "workspace"), &[]);
    assert!(!ok, "реестр с членом без таблицы линтов собрался");
    assert!(text.contains("E0080"), "{text}");
    assert!(text.contains("the member alpha"), "{text}");
    assert!(text.contains("lints=none"), "{text}");
}

/// Контроль: манифест члена записан долгом на единицу — реестр собирается.
#[test]
fn a_recorded_manifest_is_known_debt_and_the_registry_builds() {
    let (ok, text) = build(
        "recorded",
        &snapshot("workspace", "own"),
        &[("crates/beta-two/Cargo.toml", 1)],
    );
    assert!(ok, "реестр с записанным долгом не собрался:\n{text}");
}

/// Атака: долг записан на другого члена — этого он не оправдывает, а запись на исправного члена
/// ещё и устарела. Оба отказа в одной сборке, каждый называет своего члена.
#[test]
fn the_debt_of_another_member_excuses_nothing_and_is_stale_itself() {
    let (ok, text) = build(
        "other",
        &snapshot("workspace", "own"),
        &[("crates/alpha/Cargo.toml", 1)],
    );
    assert!(!ok, "реестр с чужим долгом собрался");
    assert!(text.contains("the member beta-two"), "{text}");
    assert!(
        text.contains("records known debt for the member alpha"),
        "{text}"
    );
}

/// Атака: член уже наследует линты, а запись осталась — устаревший долг роняет сборку.
#[test]
fn a_record_for_a_member_that_inherits_the_lints_is_stale() {
    let (ok, text) = build(
        "stale",
        &snapshot("workspace", "workspace"),
        &[("crates/beta-two/Cargo.toml", 1)],
    );
    assert!(!ok, "реестр с устаревшей записью собрался");
    assert!(text.contains("E0080"), "{text}");
    assert!(
        text.contains("records known debt for the member beta-two"),
        "{text}"
    );
    assert!(text.contains("remove the known entry"), "{text}");
}

// --- отказы скана ---

fn refused(tag: &str, snapshot: Option<&str>, known: &[(&str, usize)], needles: &[&str]) {
    let root = fixture(
        GROUP,
        tag,
        snapshot,
        &[("r-lints.rs", rule("r-lints", MEASURE, known))],
    );
    let error = emit(&root).expect_err(tag).to_string();
    for needle in needles {
        assert!(error.contains(needle), "{tag}: нет «{needle}»: {error}");
    }
}

/// Правило о графе без снимка проверять нечем: молчаливый проход был бы пустой проверкой.
#[test]
fn a_graph_rule_without_a_snapshot_is_refused_with_the_fix() {
    refused(
        "no-snapshot",
        None,
        &[],
        &["r-lints.rs", "workspace.tsv", "cargo dacc emit workspace"],
    );
}

/// Снимок без членов — тоже пустая проверка.
#[test]
fn a_graph_rule_over_a_snapshot_without_members_is_refused() {
    refused(
        "empty-snapshot",
        Some(HEADER),
        &[],
        &["r-lints.rs", "no members"],
    );
}

/// Запись долга называет манифест члена; путь, что не манифест ни одного члена, — отказ с путём.
#[test]
fn a_known_path_that_is_no_member_manifest_is_refused() {
    let snapshot = snapshot("workspace", "own");
    refused(
        "bad-path",
        Some(&snapshot),
        &[("crates/beta-two/src/lib.rs", 1)],
        &["r-lints.rs", "crates/beta-two/src/lib.rs", "manifest"],
    );
}

/// Мера члена — 0 или 1: запись на другое число — отказ, а не молчаливая подгонка.
#[test]
fn a_known_measure_other_than_one_is_refused() {
    let snapshot = snapshot("workspace", "own");
    refused(
        "bad-measure",
        Some(&snapshot),
        &[("crates/beta-two/Cargo.toml", 2)],
        &["r-lints.rs", "crates/beta-two/Cargo.toml", "1"],
    );
}

/// Снимок прежнего формата (зависимости без вида) сборка реестра не читает: отказ называет
/// лечение. Правила графа тут ни при чём — отказ прежде любого суждения.
#[test]
fn a_snapshot_of_the_old_format_is_refused_with_the_fix() {
    let old = format!(
        "# порождено cargo dacc emit workspace — не править\n{}{}",
        line("alpha", "crates/alpha", "workspace", "no", ""),
        line("beta-two", "crates/beta-two", "workspace", "no", "alpha"),
    );
    refused(
        "old-format",
        Some(&old),
        &[],
        &[
            "workspace.tsv",
            "`alpha` has no kind",
            "cargo dacc emit workspace",
        ],
    );
}

/// Порождённые утверждения: на каждого члена утверждение о линтах, а о записи — только на того,
/// чей манифест записан. Они не проглочены комментарием.
#[test]
fn the_scan_emits_one_assertion_per_member_and_one_per_record() {
    let snapshot = snapshot("workspace", "own");
    let root = fixture(
        GROUP,
        "emitted",
        Some(&snapshot),
        &[(
            "r-lints.rs",
            rule("r-lints", MEASURE, &[("crates/beta-two/Cargo.toml", 1)]),
        )],
    );
    let plan = emit(&root).expect("правило графа принято");
    let judged = |manifest: &str, lints: &str| {
        format!(
            "dacc_work::lints_inherited_or_known(&r_lints::RULE, \"{manifest}\", dacc_work::Lints::{lints})"
        )
    };
    assert!(
        plan.contains(&judged("crates/alpha/Cargo.toml", "Workspace")),
        "{plan}"
    );
    assert!(
        plan.contains(&judged("crates/beta-two/Cargo.toml", "Own")),
        "{plan}"
    );
    let still = |manifest: &str, lints: &str| {
        format!(
            "dacc_work::lints_known_still_needed(&r_lints::RULE, \"{manifest}\", dacc_work::Lints::{lints})"
        )
    };
    assert!(
        plan.contains(&still("crates/beta-two/Cargo.toml", "Own")),
        "{plan}"
    );
    assert!(
        !plan.contains(&still("crates/alpha/Cargo.toml", "Workspace")),
        "{plan}"
    );
    for (number, line) in plan.lines().enumerate() {
        assert!(
            !(line.trim_start().starts_with("//") && line.contains("const _")),
            "{number}: проверка проглочена комментарием: {line}"
        );
    }
}

/// Реестр без правил графа снимка не требует: правило судит снимок, снимок не требует правила.
#[test]
fn a_registry_without_graph_rules_needs_no_snapshot() {
    let root = fixture(
        GROUP,
        "no-graph-rule",
        None,
        &[(
            "r-no-mod-rs.rs",
            rule("r-no-mod-rs", "dacc_rules::Measure::NoModRs", &[]),
        )],
    );
    let plan = emit(&root).expect("реестр без правил графа принят");
    assert!(!plan.contains("lints_inherited_or_known"), "{plan}");
}
