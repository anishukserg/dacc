//! Мера `Acyclic` в сборке реестра (работа w-rule-acyclic, решение 68): граф членов снимка по рёбрам
//! зависимостей названных видов (пусто — всех) не имеет цикла. Граф судит компилятор: скан
//! порождает одно утверждение на правило с членами и рёбрами снимка, и цикл роняет сборку реестра
//! ошибкой E0080, чьё сообщение называет правило, виды и один цикл путём `a -> b -> a`.
//!
//! Первая группа — настоящие сборки крейта-фикстуры (красное и зелёное), вторая — отказы скана
//! без компиляции.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 3 места на 2026-12-15")]

#[path = "support/registry_build.rs"]
mod registry_build;
use registry_build::{cargo_build, emit, fixture, line, rule, stderr, HEADER};

const GROUP: &str = "dacc-scan-graph-cycles";

/// Строка снимка члена с зависимостями `deps`.
fn member(name: &str, deps: &str) -> String {
    line(name, &format!("crates/{name}"), "workspace", "no", deps)
}

/// Снимок из строк членов.
fn snapshot(members: &[String]) -> String {
    format!("{HEADER}{}", members.concat())
}

/// Мера `Acyclic` записью: `kinds` — виды проверки, пустой перечень — все.
fn acyclic(kinds: &[&str]) -> String {
    let list: Vec<String> = kinds.iter().map(|kind| format!("{kind:?}")).collect();
    format!(
        "dacc_rules::Measure::Acyclic {{ kinds: &[{}] }}",
        list.join(", ")
    )
}

/// Ацикличный граф: `beta` зависит от `alpha`, `gamma` — от `beta` и dev от `alpha`.
fn clean() -> String {
    snapshot(&[
        member("alpha", ""),
        member("beta", "alpha:normal"),
        member("gamma", "alpha:dev,beta:normal"),
    ])
}

/// Цикл из обычных зависимостей: `alpha` -> `gamma` -> `beta-two` -> `alpha`.
fn normal_cycle() -> String {
    snapshot(&[
        member("alpha", "gamma:normal"),
        member("beta-two", "alpha:normal"),
        member("gamma", "beta-two:normal"),
    ])
}

/// Цикл замыкает dev-зависимость: `delta` -> `epsilon` (dev), `epsilon` -> `delta` (обычная).
fn dev_cycle() -> String {
    snapshot(&[
        member("delta", "epsilon:dev"),
        member("epsilon", "delta:normal"),
    ])
}

fn build(tag: &str, snapshot: &str, measure: &str) -> (bool, String) {
    let root = fixture(
        GROUP,
        tag,
        Some(snapshot),
        &[("r-cycles.rs", rule("r-cycles", measure, &[]))],
    );
    let built = cargo_build(GROUP, &root);
    (built.status.success(), stderr(&built))
}

// --- сборка: красное и зелёное ---

/// Контроль: граф без цикла собирается при любом перечне видов.
#[test]
fn an_acyclic_graph_builds() {
    for (tag, kinds) in [
        ("clean-all", &[][..]),
        ("clean-nb", &["normal", "build"][..]),
    ] {
        let (ok, text) = build(tag, &clean(), &acyclic(kinds));
        assert!(ok, "{tag}: ацикличный граф не собрался:\n{text}");
    }
}

/// Атака: цикл из обычных зависимостей — сборка падает, сообщение называет правило, виды и цикл.
#[test]
fn a_cycle_breaks_the_registry_build_naming_the_rule_the_kinds_and_the_path() {
    let (ok, text) = build("cycle", &normal_cycle(), &acyclic(&["normal", "build"]));
    assert!(!ok, "реестр с циклом собрался");
    for needle in [
        "E0080",
        "the rule r-cycles",
        "normal, build dependencies",
        "has a cycle alpha -> gamma -> beta-two -> alpha",
    ] {
        assert!(text.contains(needle), "нет «{needle}»:\n{text}");
    }
}

/// Граф судится рёбрами названных видов: цикл, замкнутый dev-зависимостью, виден проверке по всем
/// видам и невиден проверке по обычным и build; по одному dev цикла нет.
#[test]
fn the_kinds_of_the_rule_decide_which_edges_make_the_graph() {
    let (ok, text) = build("dev-excluded", &dev_cycle(), &acyclic(&["normal", "build"]));
    assert!(
        ok,
        "цикл через dev-зависимость уронил проверку без dev:\n{text}"
    );
    let (ok, text) = build("dev-only", &dev_cycle(), &acyclic(&["dev"]));
    assert!(ok, "один dev-ребро — цикл:\n{text}");
    let (ok, text) = build("dev-all", &dev_cycle(), &acyclic(&[]));
    assert!(
        !ok,
        "цикл через dev-зависимость не пойман проверкой по всем видам"
    );
    assert!(text.contains("E0080"), "{text}");
    assert!(
        text.contains("normal, build, dev dependencies has a cycle"),
        "{text}"
    );
    assert!(text.contains("delta -> epsilon -> delta"), "{text}");
}

/// Масштаб: граф в триста членов и вдвое больше рёбер вычисляется компилятором, хотя обход идёт
/// дольше предела «вычисление длится долго» (`long_running_const_eval`; на четырёхстах членах он
/// сработал бы), и цикл на дальнем конце цепочки виден.
#[test]
fn a_large_graph_is_still_judged_by_the_compiler() {
    let chain = |closing: &str| {
        let members: Vec<String> = (0..300)
            .map(|index| {
                let deps = match index {
                    0 => closing.to_owned(),
                    _ => format!("m{}:normal,m0:dev", index - 1),
                };
                member(&format!("m{index}"), &deps)
            })
            .collect();
        snapshot(&members)
    };
    let (ok, text) = build("large-clean", &chain(""), &acyclic(&[]));
    assert!(ok, "большой ацикличный граф не собрался:\n{text}");
    let (ok, text) = build("large-cycle", &chain("m299:normal"), &acyclic(&[]));
    assert!(!ok, "цикл по всей цепочке не пойман");
    assert!(text.contains("E0080"), "{text}");
    assert!(text.contains("m0 -> m299 -> m298"), "{text}");
}

// --- отказы скана ---

fn refused(tag: &str, snapshot: Option<&str>, known: &[(&str, usize)], needles: &[&str]) {
    let root = fixture(
        GROUP,
        tag,
        snapshot,
        &[("r-cycles.rs", rule("r-cycles", &acyclic(&[]), known))],
    );
    let error = emit(&root).expect_err(tag).to_string();
    for needle in needles {
        assert!(error.contains(needle), "{tag}: нет «{needle}»: {error}");
    }
}

#[test]
fn a_cycle_rule_without_a_snapshot_is_refused_with_the_fix() {
    refused(
        "no-snapshot",
        None,
        &[],
        &["r-cycles.rs", "workspace.tsv", "cargo dacc emit workspace"],
    );
}

/// Граф с зависимостью от того, чего нет среди членов, судить нечем: отказ называет и того, кто
/// зависит, и того, от кого.
#[test]
fn a_dependency_on_a_name_that_is_no_member_is_refused() {
    let snapshot = snapshot(&[member("alpha", "ghost:normal")]);
    refused(
        "ghost",
        Some(&snapshot),
        &[],
        &["r-cycles.rs", "`alpha`", "`ghost`", "not a member"],
    );
}

/// Цикл не бывает долгом одного члена: у правила нет известного долга.
#[test]
fn a_cycle_rule_has_no_known_debt() {
    let snapshot = clean();
    refused(
        "debt",
        Some(&snapshot),
        &[("crates/alpha/Cargo.toml", 1)],
        &["r-cycles.rs", "known debt", "remove one"],
    );
}

/// Порождённое утверждение несёт членов и все рёбра снимка, с видами; оно не проглочено
/// комментарием.
#[test]
fn the_scan_emits_one_assertion_with_the_members_and_every_edge() {
    let root = fixture(
        GROUP,
        "emitted",
        Some(&clean()),
        &[("r-cycles.rs", rule("r-cycles", &acyclic(&["normal"]), &[]))],
    );
    let plan = emit(&root).expect("правило цикла принято");
    for needle in [
        "dacc_work::graph_is_acyclic(",
        "&r_cycles::RULE",
        "&[\"alpha\", \"beta\", \"gamma\"]",
        "(\"beta\", \"alpha\", dacc_work::DepKind::Normal)",
        "(\"gamma\", \"alpha\", dacc_work::DepKind::Dev)",
        "(\"gamma\", \"beta\", dacc_work::DepKind::Normal)",
        "is not acyclic",
    ] {
        assert!(plan.contains(needle), "нет «{needle}»:\n{plan}");
    }
    for (number, line) in plan.lines().enumerate() {
        assert!(
            !(line.trim_start().starts_with("//") && line.contains("const _")),
            "{number}: проверка проглочена комментарием: {line}"
        );
    }
}
