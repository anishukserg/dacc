//! Шаг калитки `rules` (решения 56 и 60, работа w-gate-rules-step): правила о
//! форме дерева судит калитка безусловно, тем же кодом вердикта, что и макрос
//! `check_crate!()`. Дерево — рабочее пространство из двух членов; снимок
//! порождает `emit workspace`, правила и записи компонентов пишет сценарий.

use crate::common;

use common::{clean, TempRepo};
use std::fs;
use std::fs::File;
use std::time::{Duration, SystemTime};

/// Запись правила размера: не больше 5 production-строк, тестовый файл —
/// до 10. Проекции порождает `emit rules` (решение 60), руками они не пишутся.
const RULE: &str = "dacc_work::rule!(\"r-file-size\",\n    origin: crate::adr::adr_2026_040,\n    measure: dacc_rules::Measure::FileLines { limit: 5, test_limit: 10 },\n    known: &[],\n);\n";

/// Корень члена с вызовом макроса; макрос объявлен тут же, чтобы член собирался.
const WITH_CALL: &str = "//! Member.\nmacro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

/// Файл ровно в шесть production-строк: выше предела правила.
const TOO_LONG: &str =
    "//! Member.\nfn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\nfn e() {}\nfn f() {}\n";

/// Освобождение компонента от вызова макроса.
const EXEMPT: &str =
    "RulesEntry::Exempt {\n        reason: NonEmptyStr::new(\"not wired yet\"),\n    }";

/// Запись компонента; `rules` — текст значения поля.
fn component(repo: &TempRepo, member: &str, rules: &str) {
    repo.write(
        &format!("doc/component/c-{member}.rs"),
        &format!(
            "dacc_work::component!(\"c-{member}\",\n    member: crate::workspace::{member},\n    subsystem: taxon!(Subsystem, Cli),\n    owner: taxon!(Team, Core),\n    rules: {rules},\n);\n"
        ),
    );
}

/// Рабочее пространство из членов `alpha` и `beta`: корни с вызовом макроса,
/// оба компонента требуют вызова, правила и снимок на месте.
fn rules_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    for member in ["alpha", "beta"] {
        repo.write(
            &format!("crates/{member}/Cargo.toml"),
            &format!("[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        repo.write(&format!("crates/{member}/src/lib.rs"), WITH_CALL);
        component(&repo, member, "RulesEntry::Macro");
    }
    repo.write("doc/rule/r-file-size.rs", RULE);
    // Команда проекта заменяет шаги cargo: сценарии ждут отказ на шаге `rules`
    // либо проход мимо него.
    repo.write("dacc.toml", "gate_command = \"true\"\n");
    for target in ["workspace", "rules"] {
        let emit = repo.tool(&["emit", target]);
        assert_eq!(emit.code, 0, "{}", emit.output());
    }
    repo
}

#[test]
fn a_file_over_the_limit_without_an_allow_entry_fails_the_rules_step() {
    let repo = rules_repo("gate-rules-over-limit");
    repo.write("crates/beta/src/big.rs", TOO_LONG);
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("beta: src/big.rs: r-file-size:"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
}

#[test]
fn every_violation_of_every_member_is_listed_sorted() {
    let repo = rules_repo("gate-rules-full-list");
    repo.write("crates/beta/src/big.rs", TOO_LONG);
    repo.write("crates/alpha/src/wide.rs", TOO_LONG);
    let run = repo.tool(&["gate"]);
    let alpha = run.stdout.find("alpha: src/wide.rs").expect("alpha");
    let beta = run.stdout.find("beta: src/big.rs").expect("beta");
    assert!(alpha < beta, "{}", run.output());
}

#[test]
fn a_file_rewritten_in_place_with_an_old_mtime_is_still_judged() {
    // Решение 60: одно дерево — один вердикт. Фингерпринт cargo ключуется по
    // времени изменения; калитка сканирует текст и артефактам не доверяет.
    let repo = rules_repo("gate-rules-stale-mtime");
    let build = clean("cargo")
        .current_dir(&repo.root)
        .args(["build", "--offline", "--workspace"])
        .output()
        .expect("cargo запустился");
    assert!(build.status.success(), "{build:?}");
    let green = repo.tool(&["gate"]);
    assert!(
        !green.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        green.output()
    );

    let path = repo.path("crates/alpha/src/lib.rs");
    let old = fs::metadata(&path)
        .and_then(|meta| meta.modified())
        .expect("время изменения");
    let old = old.min(SystemTime::now() - Duration::from_secs(3600));
    fs::write(&path, format!("{WITH_CALL}{TOO_LONG}")).expect("файл переписан");
    File::options()
        .write(true)
        .open(&path)
        .and_then(|file| file.set_modified(old))
        .expect("время изменения возвращено");

    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("alpha: src/lib.rs: r-file-size:"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
}

#[test]
fn a_macro_component_without_the_call_in_the_root_names_the_member() {
    let repo = rules_repo("gate-rules-no-call");
    // Вызов в комментарии и в строке — не вызов.
    repo.write(
        "crates/beta/src/lib.rs",
        "//! Member.\n// dacc::check_crate!();\nconst S: &str = \"check_crate!(\";\n",
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("beta: src/lib.rs: check_crate!() is missing"),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("alpha: "), "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
}

/// Отказ о пропущенном вызове называет и второй выход: освободить компонент записью `component!`
/// с `rules: RulesEntry::Exempt { reason: … }` (работа w-trial-refusals).
#[test]
fn a_missing_call_advises_how_to_exempt_the_component() {
    let repo = rules_repo("gate-rules-no-call-advice");
    repo.write("crates/beta/src/lib.rs", "//! Member.\n");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains(
            "beta: src/lib.rs: check_crate!() is missing — add dacc::check_crate!() to the crate root, or exempt the component: set rules: RulesEntry::Exempt { reason: … } in its component! record\n"
        ),
        "{}",
        run.output()
    );
}

#[test]
fn an_exempt_component_does_not_need_the_call() {
    let repo = rules_repo("gate-rules-exempt");
    repo.write("crates/beta/src/lib.rs", "//! Member.\n");
    component(&repo, "beta", EXEMPT);
    let run = repo.tool(&["gate"]);
    assert!(
        !run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
}

#[test]
fn an_unreadable_rules_projection_fails_closed() {
    let repo = rules_repo("gate-rules-bad-projection");
    repo.write("dacc.rules", "r-file-size\tno-such-measure\n");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.verdict().contains("dacc.rules"), "{}", run.output());
}

#[test]
fn no_rules_and_no_rule_records_is_a_step_not_run() {
    let repo = rules_repo("gate-rules-not-run");
    for path in [
        "dacc.rules",
        "doc/rule/r-file-size.rs",
        "crates/alpha/dacc.allow",
        "crates/beta/dacc.allow",
    ] {
        fs::remove_file(repo.path(path)).expect("правила убраны");
    }
    let run = repo.tool(&["gate"]);
    assert!(
        run.stdout.contains("rules: no dacc.rules") && run.stdout.contains("step not run"),
        "{}",
        run.output()
    );
    assert!(
        !run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
}

#[test]
fn rule_records_without_the_projection_are_refused() {
    let repo = rules_repo("gate-rules-no-projection");
    fs::remove_file(repo.path("dacc.rules")).expect("правила убраны");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.verdict().contains("dacc.rules"), "{}", run.output());
}

/// `Cargo.toml.orig` в каталоге члена выключает `check_crate!()` в сборке: в
/// дереве исходников это отказ с собственным кодом, путём и строкой `fix:`.
#[test]
fn a_packaged_marker_in_a_member_directory_is_refused() {
    let repo = rules_repo("gate-rules-packaged-marker");
    repo.write(
        "crates/beta/Cargo.toml.orig",
        "[package]\nname = \"beta\"\n",
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: rules: crates/beta/Cargo.toml.orig")
            && run.verdict().ends_with("[packaged-marker-in-tree]"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains(
            "fix: remove crates/beta/Cargo.toml.orig: it marks a packaged crate and switches check_crate!() off\n"
        ),
        "{}",
        run.output()
    );
    let json = repo.tool(&["gate", "--format", "json"]);
    assert!(
        json.stdout.contains("\"code\":\"packaged-marker-in-tree\""),
        "{}",
        json.output()
    );
}

/// Без маркера тот же член проходит шаг: отказ вызывает именно файл.
#[test]
fn a_member_without_the_marker_passes_the_rules_step() {
    let repo = rules_repo("gate-rules-no-marker");
    let run = repo.tool(&["gate"]);
    assert!(
        !run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
}
