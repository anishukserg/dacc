//! Параметры меры `ForbiddenPattern` как ручки ослабления (ADR-2026-061 и 068, работа
//! w-rule-forbidden-pattern): шире область, другой шаблон, `production_only` из false в true и
//! рост известного долга числом вхождений ослабляют правило и требуют трейлер `Dacc-Loosen`;
//! обратные шаги ужесточают и трейлера не требуют. Оба пути держат правило: команда commit
//! (хук commit-msg по индексу) и `msg-check --range` по истории.

mod common;

use common::{Run, TempRepo};

const TAXONOMY: &str = "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n";
const WORK: &str = "dacc_work::work!(\"w-dec\",\n    title: NonEmptyStr::new(\"Решение\"),\n    origin: WorkOrigin::Decision { adr: crate::adr::a_x },\n);\n";
const LOCK: &str = "version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"1.0.0\"\n";
const HEADER: &str = "# порождено cargo dacc emit rules — не править\n";
const ALLOW_PATH: &str = "crates/a/dacc.allow";

/// Проекция правил с одним правилом `ForbiddenPattern`.
fn rules(pattern: &str, scope: &str, production_only: bool) -> String {
    format!(
        "{HEADER}r-env\tforbidden-pattern\tpattern={pattern},scope={scope},production_only={production_only}\n"
    )
}

/// Список долга члена `a`: один файл с `count` вхождениями.
fn allow(count: usize) -> String {
    format!("{HEADER}r-env\tsrc/query/a.rs\t{count}\tw-dec\n")
}

/// Исходное состояние: правило `from`, долг в три вхождения, коммит с хуком commit-msg.
fn base(name: &str, from: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-dec.rs", WORK);
    repo.write("Cargo.lock", LOCK);
    repo.write("dacc.toml", "doctest_floor = \"47\"\n");
    repo.write("dacc.rules", from);
    repo.write(ALLOW_PATH, &allow(3));
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): база",
        "-m",
        "Dacc-Work: w-dec",
    ]);
    repo
}

fn message(trailer: Option<&str>) -> String {
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    format!("[FEAT](cli): правило\n\nDacc-Work: w-dec\n{extra}")
}

/// Путь команды commit: хук проверяет индекс.
fn commit(repo: &TempRepo, trailer: Option<&str>, paths: &[&str]) -> Run {
    let file = repo.outside("message.txt", &message(trailer));
    let mut args = vec![
        "commit",
        "--no-regen",
        "-F",
        file.to_str().expect("путь в UTF-8"),
        "--",
    ];
    args.extend_from_slice(paths);
    repo.tool(&args)
}

/// Что меняет коммит: проекция правил или список долга.
enum Change<'a> {
    Rules(&'a str),
    Allow(String),
}

impl Change<'_> {
    fn apply(&self, repo: &TempRepo) -> &'static str {
        match self {
            Change::Rules(text) => {
                repo.write("dacc.rules", text);
                "dacc.rules"
            }
            Change::Allow(text) => {
                repo.write(ALLOW_PATH, text);
                ALLOW_PATH
            }
        }
    }
}

/// Ослабление отказывается без трейлера и с пустой причиной, принимается с причиной; ручка и
/// названные части видны в отказе. `msg-check --range` отказывает так же.
fn loosens(name: &str, from: &str, change: &Change, knob: &str, names: &[&str]) {
    let repo = base(&format!("{name}-hook"), from);
    let path = change.apply(&repo);
    for trailer in [None, Some("Dacc-Loosen:"), Some("Dacc-Loosen:   ")] {
        let run = commit(&repo, trailer, &[path]);
        assert_eq!(run.code, 4, "{trailer:?}: {}", run.output());
        let out = run.output();
        assert!(out.contains("loosening-unstated"), "{out}");
        assert!(out.contains(knob), "нет ручки «{knob}»: {out}");
        for named in names {
            assert!(out.contains(named), "нет «{named}»: {out}");
        }
    }
    let run = commit(&repo, Some("Dacc-Loosen: осознанное решение"), &[path]);
    assert_eq!(run.code, 0, "{}", run.output());

    let repo = base(&format!("{name}-range"), from);
    let before = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let path = change.apply(&repo);
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", &message(None)]);
    let run = repo.tool(&["msg-check", "--range", &format!("{before}..HEAD")]);
    assert_eq!(run.code, 1, "{path}: {}", run.output());
    assert!(run.stderr.contains(knob), "{}", run.output());
}

/// Ужесточение принимается без трейлера.
fn tightens(name: &str, from: &str, change: &Change) {
    let repo = base(name, from);
    let path = change.apply(&repo);
    let run = commit(&repo, None, &[path]);
    assert_eq!(run.code, 0, "{}", run.output());
}

const SCOPE: &str = "src/query/**;src/engine/**;!src/query/gen/**;!src/engine/gen/**";

#[test]
fn a_wider_scope_is_a_loosening() {
    let from = rules("std::env::var", SCOPE, false);
    // Добавленный включающий шаблон.
    let wider = rules("std::env::var", &format!("{SCOPE};src/other/**"), false);
    loosens(
        "scope-added",
        &from,
        &Change::Rules(&wider),
        "dacc.rules scope widened",
        &["r-env", "added `src/other/**`"],
    );
    // Снятое исключение.
    let fewer = rules(
        "std::env::var",
        "src/query/**;src/engine/**;!src/query/gen/**",
        false,
    );
    loosens(
        "scope-exclusion-removed",
        &from,
        &Change::Rules(&fewer),
        "dacc.rules scope widened",
        &["r-env", "removed the exclusion `src/engine/gen/**`"],
    );
    // Переписанный шаблон — новый шаблон: язык шаблонов не сравнивается.
    let rewritten = rules(
        "std::env::var",
        "src/query/*;src/engine/**;!src/query/gen/**;!src/engine/gen/**",
        false,
    );
    loosens(
        "scope-rewritten",
        &from,
        &Change::Rules(&rewritten),
        "dacc.rules scope widened",
        &["added `src/query/*`"],
    );
}

#[test]
fn a_narrower_scope_is_a_tightening() {
    let from = rules("std::env::var", SCOPE, false);
    let fewer_includes = rules(
        "std::env::var",
        "src/query/**;!src/query/gen/**;!src/engine/gen/**",
        false,
    );
    tightens(
        "scope-include-removed",
        &from,
        &Change::Rules(&fewer_includes),
    );
    let more_excludes = rules(
        "std::env::var",
        &format!("{SCOPE};!src/query/old/**"),
        false,
    );
    tightens(
        "scope-exclusion-added",
        &from,
        &Change::Rules(&more_excludes),
    );
}

#[test]
fn a_pattern_that_catches_less_is_a_loosening() {
    let from = rules("std::env::var", SCOPE, false);
    for (name, pattern) in [
        ("pattern-sibling", "std::env::var_os"),
        ("pattern-longer", "std::env::var::x"),
        ("pattern-other", "Rc"),
    ] {
        let changed = rules(pattern, SCOPE, false);
        loosens(
            name,
            &from,
            &Change::Rules(&changed),
            "dacc.rules pattern changed",
            &["r-env", "`std::env::var`", &format!("`{pattern}`")],
        );
    }
}

#[test]
fn a_pattern_that_catches_more_is_a_tightening() {
    let from = rules("std::env::var", SCOPE, false);
    for (name, pattern) in [
        ("pattern-suffix", "env::var"),
        ("pattern-prefix", "std::env"),
        ("pattern-single", "var"),
        ("pattern-spacing", "std :: env :: var"),
    ] {
        tightens(name, &from, &Change::Rules(&rules(pattern, SCOPE, false)));
    }
}

#[test]
fn turning_production_only_on_is_a_loosening_and_off_is_a_tightening() {
    let off = rules("std::env::var", SCOPE, false);
    let on = rules("std::env::var", SCOPE, true);
    loosens(
        "production-only-on",
        &off,
        &Change::Rules(&on),
        "dacc.rules production_only enabled",
        &["r-env", "false -> true"],
    );
    tightens("production-only-off", &on, &Change::Rules(&off));
}

#[test]
fn a_raised_known_count_is_a_loosening_and_a_lowered_one_is_a_tightening() {
    let from = rules("std::env::var", SCOPE, true);
    loosens(
        "count-raised",
        &from,
        &Change::Allow(allow(4)),
        "dacc.allow measure raised",
        &[ALLOW_PATH, "r-env", "src/query/a.rs", "3", "4"],
    );
    tightens("count-lowered", &from, &Change::Allow(allow(2)));
    // Новая запись на другой файл — новый долг.
    let more = format!("{}r-env\tsrc/query/b.rs\t1\tw-dec\n", allow(3));
    loosens(
        "count-new-file",
        &from,
        &Change::Allow(more),
        "dacc.allow entry added",
        &["src/query/b.rs"],
    );
}

/// Правило с шаблоном, добавленное целиком, — ужесточение; снятое — ослабление, как у остальных.
#[test]
fn adding_a_pattern_rule_tightens_and_removing_it_loosens() {
    let with = rules("std::env::var", SCOPE, true);
    let without = HEADER.to_owned();
    tightens("rule-added", &without, &Change::Rules(&with));
    loosens(
        "rule-removed",
        &with,
        &Change::Rules(&without),
        "dacc.rules rule removed",
        &["r-env"],
    );
}

/// Все ослабленные параметры одного коммита называются вместе, одной причиной.
#[test]
fn every_loosened_parameter_of_one_commit_is_named() {
    let from = rules("std::env::var", "src/query/**", false);
    let to = rules("Rc", "src/**", true);
    let repo = base("patterns-many", &from);
    repo.write("dacc.rules", &to);
    let run = commit(&repo, None, &["dacc.rules"]);
    assert_eq!(run.code, 4, "{}", run.output());
    let out = run.output();
    for named in [
        "dacc.rules pattern changed",
        "dacc.rules scope widened",
        "dacc.rules production_only enabled",
    ] {
        assert!(out.contains(named), "нет «{named}»: {out}");
    }
}

// --- MarkerNear (работа w-rule-marker-near): окно, пометка, шаблон, область и флаг ---

/// Проекция правил с одним правилом `MarkerNear`. Идентификатор тот же `r-env`, что в основе:
/// на него ссылается список долга, который строит `base`.
fn marker_rules(
    pattern: &str,
    marker: &str,
    window: usize,
    scope: &str,
    production_only: bool,
) -> String {
    format!(
        "{HEADER}r-env\tmarker-near\tpattern={pattern},marker={marker},window={window},scope={scope},production_only={production_only}\n"
    )
}

fn safety(marker: &str, window: usize) -> String {
    marker_rules("unsafe {", marker, window, SCOPE, true)
}

#[test]
fn a_wider_window_is_a_loosening_and_a_narrower_one_is_a_tightening() {
    let from = safety("SAFETY:", 2);
    loosens(
        "window-wider",
        &from,
        &Change::Rules(&safety("SAFETY:", 5)),
        "dacc.rules window widened",
        &["r-env", "window 2 -> 5"],
    );
    tightens(
        "window-narrower",
        &from,
        &Change::Rules(&safety("SAFETY:", 1)),
    );
    tightens("window-zero", &from, &Change::Rules(&safety("SAFETY:", 0)));
}

/// Пометка, которая не содержит прежнюю, годна и комментариям без прежней — ослабление; пометка,
/// её содержащая, — ужесточение (направление доказано: `MeasureBuf::loosened_by`).
#[test]
fn a_changed_marker_is_a_loosening_unless_it_extends_the_old_one() {
    let from = safety("SAFETY:", 2);
    for (name, marker) in [
        ("marker-other", "JUSTIFIED:"),
        ("marker-shorter", "SAFETY"),
        ("marker-case", "safety:"),
    ] {
        loosens(
            name,
            &from,
            &Change::Rules(&safety(marker, 2)),
            "dacc.rules marker changed",
            &["r-env", "`SAFETY:`", &format!("`{marker}`")],
        );
    }
    tightens(
        "marker-extended",
        &from,
        &Change::Rules(&safety("SAFETY: invariant", 2)),
    );
}

#[test]
fn the_pattern_scope_and_flag_of_a_marker_rule_are_knobs_like_a_forbidden_rule() {
    let from = marker_rules("unsafe {", "SAFETY:", 2, SCOPE, false);
    loosens(
        "marker-pattern",
        &from,
        &Change::Rules(&marker_rules("unsafe fn", "SAFETY:", 2, SCOPE, false)),
        "dacc.rules pattern changed",
        &["r-env", "`unsafe{`", "`unsafe fn`"],
    );
    tightens(
        "marker-pattern-shorter",
        &from,
        &Change::Rules(&marker_rules("unsafe", "SAFETY:", 2, SCOPE, false)),
    );
    loosens(
        "marker-scope",
        &from,
        &Change::Rules(&marker_rules(
            "unsafe {",
            "SAFETY:",
            2,
            &format!("{SCOPE};src/other/**"),
            false,
        )),
        "dacc.rules scope widened",
        &["r-env", "added `src/other/**`"],
    );
    loosens(
        "marker-production-only",
        &from,
        &Change::Rules(&marker_rules("unsafe {", "SAFETY:", 2, SCOPE, true)),
        "dacc.rules production_only enabled",
        &["r-env", "false -> true"],
    );
}

/// Известный долг по правилу `MarkerNear` — число вхождений без пометки, и его рост ослабляет.
#[test]
fn a_raised_known_count_of_a_marker_rule_is_a_loosening() {
    let from = safety("SAFETY:", 2);
    loosens(
        "marker-count-raised",
        &from,
        &Change::Allow(allow(4)),
        "dacc.allow measure raised",
        &[ALLOW_PATH, "r-env", "src/query/a.rs", "3", "4"],
    );
    tightens("marker-count-lowered", &from, &Change::Allow(allow(2)));
}

/// Смена вида меры — ослабление: пометка из правила не переходит в запрет и обратно.
#[test]
fn a_change_between_a_marker_rule_and_a_forbidden_rule_is_a_loosening() {
    let marker = safety("SAFETY:", 2);
    let forbidden = rules("unsafe {", SCOPE, true);
    loosens(
        "kind-to-forbidden",
        &marker,
        &Change::Rules(&forbidden),
        "dacc.rules measure changed",
        &["r-env", "marker-near -> forbidden-pattern"],
    );
    loosens(
        "kind-to-marker",
        &forbidden,
        &Change::Rules(&marker),
        "dacc.rules measure changed",
        &["r-env", "forbidden-pattern -> marker-near"],
    );
}

/// Все ослабленные параметры правила `MarkerNear` в одном коммите называются вместе.
#[test]
fn every_loosened_parameter_of_a_marker_rule_in_one_commit_is_named() {
    let from = marker_rules("unsafe {", "SAFETY:", 2, "src/query/**", false);
    let to = marker_rules("unsafe fn", "JUSTIFIED:", 5, "src/**", true);
    let repo = base("marker-many", &from);
    repo.write("dacc.rules", &to);
    let run = commit(&repo, None, &["dacc.rules"]);
    assert_eq!(run.code, 4, "{}", run.output());
    let out = run.output();
    for named in [
        "dacc.rules pattern changed",
        "dacc.rules marker changed",
        "dacc.rules window widened",
        "dacc.rules scope widened",
        "dacc.rules production_only enabled",
    ] {
        assert!(out.contains(named), "нет «{named}»: {out}");
    }
}
