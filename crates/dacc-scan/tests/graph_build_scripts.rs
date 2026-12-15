//! Мера `BuildScripts` в сборке реестра (работа w-rule-build-scripts, решение 68): build-скрипт
//! (`build=yes` в снимке) разрешён только членам, названным в `allowed`. Граф судит компилятор: скан
//! порождает на каждого члена утверждение, и build-скрипт у члена вне перечня роняет сборку реестра
//! ошибкой E0080, чьё сообщение называет правило и член. Название члена без build-скрипта — устаревшее
//! разрешение, и оно тоже роняет сборку: храповик двусторонний.
//!
//! Первая группа — настоящие сборки крейта-фикстуры (красное и зелёное), вторая — отказы скана
//! без компиляции.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]

#[path = "support/registry_build.rs"]
mod registry_build;
use registry_build::{cargo_build, emit, fixture, line, rule, stderr, HEADER};

const GROUP: &str = "dacc-scan-graph-scripts";

/// Снимок из трёх членов: у `alpha` build-скрипта нет, у `beta-two` и `gamma` — `build=yes`.
fn snapshot() -> String {
    format!(
        "{HEADER}{}{}{}",
        line("alpha", "crates/alpha", "workspace", "no", ""),
        line("beta-two", "crates/beta-two", "workspace", "yes", ""),
        line("gamma", "crates/gamma", "workspace", "yes", ""),
    )
}

/// Мера `BuildScripts` записью.
fn scripts(allowed: &[&str]) -> String {
    let list: Vec<String> = allowed.iter().map(|name| format!("{name:?}")).collect();
    format!(
        "dacc_rules::Measure::BuildScripts {{ allowed: &[{}] }}",
        list.join(", ")
    )
}

fn build(tag: &str, snapshot: &str, allowed: &[&str]) -> (bool, String) {
    let root = fixture(
        GROUP,
        tag,
        Some(snapshot),
        &[("r-scripts.rs", rule("r-scripts", &scripts(allowed), &[]))],
    );
    let built = cargo_build(GROUP, &root);
    (built.status.success(), stderr(&built))
}

// --- сборка: красное и зелёное ---

/// Контроль: build-скрипты есть ровно у названных членов — реестр собирается.
#[test]
fn a_registry_whose_build_scripts_are_all_allowed_builds() {
    let (ok, text) = build("allowed", &snapshot(), &["beta-two", "gamma"]);
    assert!(ok, "реестр с разрешёнными скриптами не собрался:\n{text}");
}

/// Контроль: build-скриптов нет вообще, перечень пуст — реестр собирается.
#[test]
fn a_workspace_without_build_scripts_builds_with_an_empty_list() {
    let clean = format!(
        "{HEADER}{}{}",
        line("alpha", "crates/alpha", "workspace", "no", ""),
        line(
            "beta-two",
            "crates/beta-two",
            "workspace",
            "no",
            "alpha:normal"
        ),
    );
    let (ok, text) = build("none", &clean, &[]);
    assert!(ok, "реестр без build-скриптов не собрался:\n{text}");
}

/// Атака: build-скрипт у члена вне перечня — сборка падает, сообщение называет правило и член, а
/// разрешённый член не упомянут.
#[test]
fn a_build_script_of_a_member_outside_the_list_breaks_the_build_naming_the_member() {
    let (ok, text) = build("outside", &snapshot(), &["beta-two"]);
    assert!(!ok, "реестр с build-скриптом вне перечня собрался");
    for needle in [
        "E0080",
        "the rule r-scripts",
        "the member gamma has a build script",
        "crates/gamma/Cargo.toml",
    ] {
        assert!(text.contains(needle), "нет «{needle}»:\n{text}");
    }
    assert!(
        !text.contains("the member beta-two has a build script"),
        "{text}"
    );
    assert!(!text.contains("the member alpha"), "{text}");
}

/// Пустой перечень запрещает build-скрипты всем: оба члена названы нарушителями.
#[test]
fn an_empty_list_names_every_member_with_a_script() {
    let (ok, text) = build("empty", &snapshot(), &[]);
    assert!(!ok);
    assert!(
        text.contains("the member beta-two has a build script"),
        "{text}"
    );
    assert!(
        text.contains("the member gamma has a build script"),
        "{text}"
    );
}

/// Атака: член назван в перечне, а build-скрипта у него нет — устаревшее разрешение роняет сборку.
#[test]
fn an_allowance_for_a_member_without_a_script_breaks_the_build() {
    let (ok, text) = build("stale", &snapshot(), &["alpha", "beta-two", "gamma"]);
    assert!(!ok, "реестр с устаревшим разрешением собрался");
    assert!(text.contains("E0080"), "{text}");
    assert!(
        text.contains(
            "allows a build script for the member alpha (crates/alpha/Cargo.toml), which has none"
        ),
        "{text}"
    );
    assert!(text.contains("remove the member from allowed"), "{text}");
    assert!(!text.contains("for the member beta-two"), "{text}");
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
        &[("r-scripts.rs", rule("r-scripts", measure, known))],
    );
    let error = emit(&root).expect_err(tag).to_string();
    for needle in needles {
        assert!(error.contains(needle), "{tag}: нет «{needle}»: {error}");
    }
}

/// Разрешение члену, которого в снимке нет, — опечатка или удалённый член: отказ называет имя.
#[test]
fn an_allowed_name_that_is_not_a_member_is_refused() {
    let snapshot = snapshot();
    refused(
        "ghost",
        Some(&snapshot),
        &scripts(&["ghost"]),
        &[],
        &["r-scripts.rs", "`ghost`", "not a member", "workspace.tsv"],
    );
}

/// Перечень сам есть перечень разрешений: известного долга у правила нет.
#[test]
fn a_build_scripts_rule_has_no_known_debt() {
    let snapshot = snapshot();
    refused(
        "debt",
        Some(&snapshot),
        &scripts(&["beta-two"]),
        &[("crates/gamma/Cargo.toml", 1)],
        &["r-scripts.rs", "known debt", "allowed"],
    );
}

#[test]
fn a_build_scripts_rule_without_a_snapshot_is_refused_with_the_fix() {
    refused(
        "no-snapshot",
        None,
        &scripts(&[]),
        &[],
        &["r-scripts.rs", "workspace.tsv", "cargo dacc emit workspace"],
    );
}

/// Порожденные утверждения: на каждого члена утверждение о build-скрипте с фактом `true` или
/// `false`, а о нужности разрешения — только на названного в перечне.
#[test]
fn the_scan_emits_one_assertion_per_member_and_one_per_allowed_name() {
    let snapshot = snapshot();
    let root = fixture(
        GROUP,
        "emitted",
        Some(&snapshot),
        &[(
            "r-scripts.rs",
            rule("r-scripts", &scripts(&["beta-two"]), &[]),
        )],
    );
    let plan = emit(&root).expect("правило build-скриптов принято");
    let judged = |name: &str, has: bool| {
        format!("dacc_work::build_script_allowed(&r_scripts::RULE, \"{name}\", {has})")
    };
    assert!(plan.contains(&judged("alpha", false)), "{plan}");
    assert!(plan.contains(&judged("beta-two", true)), "{plan}");
    assert!(plan.contains(&judged("gamma", true)), "{plan}");
    let needed = |name: &str, has: bool| {
        format!("dacc_work::build_allowance_needed(&r_scripts::RULE, \"{name}\", {has})")
    };
    assert!(plan.contains(&needed("beta-two", true)), "{plan}");
    assert!(!plan.contains(&needed("gamma", true)), "{plan}");
    assert!(!plan.contains(&needed("alpha", false)), "{plan}");
    for (number, line) in plan.lines().enumerate() {
        assert!(
            !(line.trim_start().starts_with("//") && line.contains("const _")),
            "{number}: проверка проглочена комментарием: {line}"
        );
    }
}
