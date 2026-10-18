//! Объявленный уровень проверяется (ADR-2026-065, работа w-level-executor):
//! запись `level!` с невыполненным требованием своего уровня — отказ калитки
//! `level-unmet`; требования кумулятивны (L3 включает L1 и L2); то, что
//! инструмент проверить пока не умеет, не проходит, а отказывает.

mod common;

use common::TempRepo;

const TAXONOMY: &str =
    "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli, Work],\n    Team => [Core],\n}\n";

fn level(subsystem: &str, level: &str) -> String {
    format!(
        "use crate::taxonomy::Subsystem;\nuse dacc_core::taxon;\nuse dacc_work::Level;\n\ndacc_work::level!(\"level-{}\",\n    subsystem: taxon!(Subsystem, {subsystem}),\n    level: Level::{level},\n);\n",
        subsystem.to_lowercase()
    )
}

/// Рабочее пространство из одного члена `alpha`, его компонент в подсистеме
/// Cli, таксономия и запись уровня; снимок порождён. Команда проекта заменяет
/// шаги cargo: отказ ждёт шаг уровней, проход — мимо него.
fn repo_with(name: &str, record: &str, toml: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    repo.write(
        "crates/alpha/Cargo.toml",
        "[package]\nname = \"alpha\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("crates/alpha/src/lib.rs", "//! Member.\n");
    repo.write(
        "doc/component/c-alpha.rs",
        "dacc_work::component!(\"c-alpha\",\n    member: crate::workspace::alpha,\n    subsystem: taxon!(Subsystem, Cli),\n    owner: taxon!(Team, Core),\n    rules: RulesEntry::Exempt,\n);\n",
    );
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/level/level-cli.rs", record);
    repo.write("dacc.toml", &format!("gate_command = \"true\"\n{toml}"));
    let emit = repo.tool(&["emit", "workspace"]);
    assert_eq!(emit.code, 0, "{}", emit.output());
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "[CHORE](cli): уровень"]);
    repo
}

/// Красный до работы: калитка не сверяла запись `level!` с требованиями, и
/// объявленный L3 проходил молча. Отказ называет подсистему, уровень и
/// требование, несёт код и строку исправления.
#[test]
fn a_declared_level_with_an_unmet_requirement_fails_the_gate_naming_it() {
    let repo = repo_with("level-unmet-l3", &level("Cli", "L3"), "");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: levels: cli declares L3"),
        "{}",
        run.output()
    );
    assert!(run.verdict().ends_with("[level-unmet]"), "{}", run.output());
    let out = run.output();
    assert!(out.contains("l2-gate"), "{out}");
    assert!(out.contains("l3-debt-capacity"), "{out}");
    assert!(out.contains("no `debt_capacity` key"), "{out}");
    let fix = out
        .lines()
        .find(|line| line.starts_with("fix: "))
        .unwrap_or_else(|| panic!("нет строки fix:\n{out}"));
    assert!(
        fix.contains("level!") && fix.contains("Dacc-Loosen"),
        "{fix}"
    );
    let json = repo.tool(&["gate", "--format", "json"]);
    assert!(
        json.stdout.contains("\"code\":\"level-unmet\""),
        "{}",
        json.output()
    );
}

/// L1 — компоненты и таксономия: с ними запись L1 проходит шаг, калитка
/// идёт дальше шага уровней (дальше она падает на cargo: в дереве нет Cargo.lock).
#[test]
fn a_level_whose_requirements_are_met_passes_the_step() {
    let repo = repo_with("level-met-l1", &level("Cli", "L1"), "");
    let run = repo.tool(&["gate"]);
    assert!(!run.output().contains("level-unmet"), "{}", run.output());
    assert!(
        !run.verdict().starts_with("GATE FAIL: levels"),
        "{}",
        run.output()
    );
}

/// Требования кумулятивны: L2 без журнала отказывает на требованиях L2, хотя
/// L1 выполнен; отказ называет невыполненные и не называет выполненные L1.
#[test]
fn requirements_are_cumulative_and_only_the_unmet_are_named() {
    let repo = repo_with("level-cumulative", &level("Cli", "L2"), "");
    let run = repo.tool(&["gate"]);
    let out = run.output();
    assert!(run.verdict().ends_with("[level-unmet]"), "{out}");
    assert!(out.contains("l2-journal"), "{out}");
    assert!(!out.contains("l1-components"), "{out}");
    assert!(!out.contains("l3-"), "{out}");
}

/// Подсистема без компонента не выполняет L1, даже когда в таксономии она есть.
#[test]
fn a_subsystem_without_a_component_does_not_meet_l1() {
    let repo = repo_with("level-no-component", &level("Cli", "L1"), "");
    repo.write("doc/level/level-work.rs", &level("Work", "L1"));
    let run = repo.tool(&["gate"]);
    let out = run.output();
    assert!(run.verdict().ends_with("[level-unmet]"), "{out}");
    assert!(out.contains("work declares L1"), "{out}");
    assert!(out.contains("l1-components"), "{out}");
    assert!(!out.contains("cli declares"), "{out}");
}

/// L4 нельзя объявить, пока метрики потока не построены: требование не
/// проходит, а отказывает, и причина честная. Независимость проверки проверена
/// (работа w-land-independence): проект без профилей допуска её не выполняет и
/// получает собственную причину, не «пока не проверяется».
#[test]
fn l4_names_flow_metrics_as_unverifiable_and_independence_by_its_own_reason() {
    let repo = repo_with("level-l4", &level("Cli", "L4"), "");
    let out = repo.tool(&["gate"]).output();
    let row = |id: &str| {
        out.lines()
            .find(|line| line.contains(id))
            .unwrap_or_else(|| panic!("нет требования {id}:\n{out}"))
            .to_owned()
    };
    assert!(
        row("l4-flow-metrics").contains("not yet verifiable by this DACC version"),
        "{out}"
    );
    let independence = row("l4-review-independence");
    assert!(
        independence.contains("0 distinct identities"),
        "{independence}"
    );
    assert!(
        !independence.contains("not yet verifiable"),
        "{independence}"
    );
}

/// Нет записей `level!` — у шага нет предмета, он называется невыполненным.
#[test]
fn no_level_records_means_the_step_is_not_run() {
    let repo = repo_with("level-none", &level("Cli", "L1"), "");
    repo.git(&["rm", "-q", "-f", "doc/level/level-cli.rs"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): без уровня",
    ]);
    let run = repo.tool(&["gate"]);
    assert!(
        run.stdout.contains("levels: no level records"),
        "{}",
        run.output()
    );
    assert!(!run.output().contains("level-unmet"), "{}", run.output());
}

/// Запись уровня, которую не разобрать, — отказ, а не молчаливый пропуск.
#[test]
fn an_unreadable_level_record_is_refused() {
    let repo = repo_with("level-garbage", "dacc_work::level!(\"level-cli\");\n", "");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: levels"),
        "{}",
        run.output()
    );
}
