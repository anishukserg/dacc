//! Правило с мерой графа на шаге калитки `rules` (работа w-rule-lints-inherited, решение 68):
//! граф рабочего пространства судит скан реестра по снимку, поэтому шаг калитки правило не судит
//! и записи долга по нему, чей путь — манифест члена, а не файл крейта, файлами крейта не
//! считает. Остальные правила той же проекции судятся как прежде.
#![expect(clippy::format_collect, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;

use common::TempRepo;

/// Корень члена с вызовом макроса; макрос объявлен тут же.
const ROOT: &str = "//! Member.\nmacro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

/// Правило графа с долгом на манифесты `known` (пути от корня рабочего пространства).
fn graph_record(known: &[&str]) -> String {
    let entries: String = known
        .iter()
        .map(|path| {
            format!(
                "        dacc_work::Known {{ path: \"{path}\", measure: 1, discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_gate) }},\n"
            )
        })
        .collect();
    format!(
        "dacc_work::rule!(\"r-lints\",\n    origin: crate::adr::adr_direct_plan,\n    \
         measure: dacc_rules::Measure::LintsInherited,\n    known: &[\n{entries}    ],\n);\n"
    )
}

/// Три члена `alpha`, `beta`, `gamma`, правило графа с долгом `known` и, если `size`, ещё и
/// правило размера файла, которое корень в три строки нарушает.
fn repo(name: &str, known: &[&str], size: bool) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/journal/README.md", "журнал\n");
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    for member in ["alpha", "beta", "gamma"] {
        repo.write(
            &format!("crates/{member}/Cargo.toml"),
            &format!("[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        repo.write(&format!("crates/{member}/src/lib.rs"), ROOT);
    }
    repo.write(
        "doc/adr/adr-direct-plan.rs",
        "dacc_knowledge::adr!(status: DocStatus::Active,);",
    );
    repo.write(
        "doc/work/w-split-gate.rs",
        "dacc_work::work!(\"w-split-gate\", title: NonEmptyStr::new(\"x\"),);",
    );
    repo.write("doc/rule/r-lints.rs", &graph_record(known));
    if size {
        repo.write(
            "doc/rule/r-size.rs",
            "dacc_work::rule!(\"r-size\",\n    origin: crate::adr::adr_direct_plan,\n    \
             measure: dacc_rules::Measure::FileLines { limit: 1, test_limit: 1 },\n    known: &[],\n);\n",
        );
    }
    // Команда проекта заменяет шаги cargo: сценарии ждут отказ на шаге `rules` либо проход мимо.
    repo.write("dacc.toml", "gate_command = \"true\"\n");
    for target in ["workspace", "rules"] {
        let emit = repo.tool(&["emit", target]);
        assert_eq!(emit.code, 0, "{}", emit.output());
    }
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): правило графа"]);
    repo
}

/// Атака на пропуск: правило графа и запись долга на манифест члена не дают шагу калитки ни одной
/// ошибки — без пропуска запись называлась бы файлом, которого нет среди просканированных.
#[test]
fn a_graph_rule_and_its_manifest_debt_pass_the_rules_step() {
    let repo = repo("gate-graph-debt", &["crates/beta/Cargo.toml"], false);
    let allow = std::fs::read_to_string(repo.path("crates/beta/dacc.allow")).expect("dacc.allow");
    assert!(
        allow.contains("r-lints\tCargo.toml\t1\tw-split-gate"),
        "{allow}"
    );
    let run = repo.tool(&["gate"]);
    assert!(
        !run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("r-lints"), "{}", run.output());
    let status = repo.tool(&["status"]);
    assert!(
        status.stdout.contains("rules: ok (3 members checked)"),
        "{}",
        status.output()
    );
}

/// Контроль: рядом с правилом графа другое правило той же проекции судится и отказывает, а
/// правило графа в перечне нарушений не названо.
#[test]
fn other_rules_of_the_projection_are_still_judged() {
    let repo = repo("gate-graph-size", &["crates/beta/Cargo.toml"], true);
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("r-size"), "{}", run.output());
    assert!(!run.stdout.contains("r-lints"), "{}", run.output());
}
