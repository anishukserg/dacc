//! Пол числа прошедших тестов (работа w-gate-tests-floor, l-cargo-config-substitutes): ключ
//! `tests_floor` в `dacc.toml` — нижняя граница числа тестов полного прогона. Раннер в
//! `.cargo/config.toml` дерева заменяет запуск тестов программой, которая выходит с нулём и ничего не
//! запускает; код выхода шага об этом молчит, и число ниже пола отказывает шагом тестов.

use crate::common;

use common::gate_probe::{json_verdict, probe_real, refused_at_the_test_step};
use common::tier::tiered_workspace;
use common::TempRepo;
use std::fs;

/// Один проходящий тест: число прошедших тестов дерева — 1.
const ONE_TEST: &str = "#[test]\nfn fine() {}\n";

/// Раннер, который выходит с нулём и тестов не запускает: бинарь теста не отвечает на `--list`.
const RUNNER_TRUE: &str = "[target.'cfg(all())']\nrunner = \"true\"\n";

/// Дерево с одним проходящим тестом и настройкой `dacc.toml` (пол атак — нуль, как у пробы).
fn tree(name: &str, config: &str) -> TempRepo {
    let repo = probe_real(name, "", &[("tests/one.rs", ONE_TEST)], "");
    repo.write("dacc.toml", &format!("doctest_floor = \"0\"\n{config}"));
    repo
}

#[test]
fn a_runner_that_runs_nothing_is_refused_with_the_number_and_the_floor() {
    let repo = tree("tests-floor-runner", "tests_floor = \"1\"\n");
    repo.write(".cargo/config.toml", RUNNER_TRUE);
    let run = repo.tool(&["gate"]);
    refused_at_the_test_step(&run);
    assert!(
        run.verdict().contains("tests passed 0 at floor 1"),
        "{}",
        run.output()
    );
    assert!(run.verdict().ends_with("[step-failed]"), "{}", run.output());
}

#[test]
fn without_the_key_a_runner_that_runs_nothing_passes_as_before() {
    // Ключ не задан — проверки числа нет (поведение 1.1): граница названа в l-cargo-config-residual.
    let repo = tree("tests-floor-unset", "");
    repo.write(".cargo/config.toml", RUNNER_TRUE);
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 0, "{}", run.output());
    // Число вердикт называет и без ключа, пола в нём нет.
    assert!(
        run.verdict().contains("; tests passed 0;"),
        "{}",
        run.output()
    );
}

#[test]
fn a_floor_above_the_number_of_passed_tests_is_refused() {
    let repo = tree("tests-floor-above", "tests_floor = \"2\"\n");
    let run = repo.tool(&["gate"]);
    refused_at_the_test_step(&run);
    assert!(
        run.verdict().contains("tests passed 1 at floor 2"),
        "{}",
        run.output()
    );
}

/// Пол — нижняя граница, не точное число: ровно пол проходит, и вердикт называет число и пол в
/// обеих формах; поле JSON — добавленное, прочие поля прежние.
#[test]
fn a_met_floor_passes_and_the_verdict_names_the_number_and_the_floor() {
    let repo = tree("tests-floor-met", "tests_floor = \"1\"\n");
    let prose = repo.tool(&["gate"]);
    assert_eq!(prose.code, 0, "{}", prose.output());
    assert!(
        prose.verdict().contains("; tests passed 1, floor 1"),
        "{}",
        prose.output()
    );
    let structured = repo.tool(&["gate", "--format", "json"]);
    let verdict = json_verdict(&structured);
    assert_eq!(verdict.get("tests_floor").number(), Some(1));
    assert_eq!(verdict.get("tests_passed").number(), Some(1));
    assert_eq!(verdict.get("attacks").number(), Some(0));
}

/// Дерево с профилем коммита и полом, которого число тестов профиля не достигает.
fn profiled(name: &str) -> TempRepo {
    let repo = tiered_workspace(name, true);
    let config = fs::read_to_string(repo.path("dacc.toml")).unwrap_or_default();
    repo.write("dacc.toml", &format!("{config}tests_floor = \"999\"\n"));
    repo.git(&["commit", "-q", "--no-verify", "-am", "пол"]);
    repo
}

#[test]
fn the_commit_tier_with_a_profile_does_not_check_the_floor_and_the_verdict_says_so() {
    let repo = profiled("tests-floor-profile");
    let run = repo.tool(&["gate", "--commit-tier"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().contains(
            "; tests floor 999 not checked (commit test profile, records tier or gate_command)"
        ),
        "{}",
        run.output()
    );
    let structured = repo.tool(&["gate", "--commit-tier", "--format", "json"]);
    let verdict = json_verdict(&structured);
    assert_eq!(verdict.get("tests_floor").number(), Some(999));
    assert!(!verdict.keys().contains(&"tests_passed"));
}

#[test]
fn the_records_tier_does_not_check_the_floor_and_the_verdict_says_so() {
    let repo = profiled("tests-floor-records");
    let run = repo.tool(&["gate", "--records-tier"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().contains(
            "; tests floor 999 not checked (commit test profile, records tier or gate_command)"
        ),
        "{}",
        run.output()
    );
}

/// Посадка и `gate --full` гоняют все тесты, и ключ профиля коммита их пол не снимает: в дереве dacc
/// профиль задан, и пол живёт только на этом пути.
#[test]
fn the_full_gate_checks_the_floor_even_where_the_commit_profile_is_set() {
    let repo = tree(
        "tests-floor-full",
        "tests_floor = \"999\"\ncommit_test_profile = \"fast\"\n",
    );
    repo.write(".config/nextest.toml", "[profile.fast]\n");
    let run = repo.tool(&["gate", "--full"]);
    refused_at_the_test_step(&run);
    assert!(
        run.verdict().contains("tests passed 1 at floor 999"),
        "{}",
        run.output()
    );
}

/// Команда проекта заменяет шаг тестов: пола нечем сверить, и вердикт говорит об этом, а не молчит.
#[test]
fn a_project_gate_command_leaves_the_floor_unchecked_and_the_verdict_says_so() {
    let repo = tree(
        "tests-floor-delegated",
        "tests_floor = \"999\"\ngate_command = \"true\"\n",
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().contains(
            "; tests floor 999 not checked (commit test profile, records tier or gate_command)"
        ),
        "{}",
        run.output()
    );
}

/// `success-output = "final"` с `final-status-level = "all"` в настройке дерева выводит вывод
/// прошедших тестов после итога прогона (`--status-level=fail` шаг закрепляет, итоговый уровень —
/// нет), и напечатанные тестом `Starting` и `Summary` открывают в разборе второй прогон. Шаг
/// закрепляет `--success-output=never`, и число не раздувается. При `immediate` вывод лежит внутри
/// прогона до `Summary` и число не растёт, поэтому сценарий взят с `final`.
#[test]
fn a_passing_test_that_prints_a_summary_does_not_inflate_the_number() {
    let repo = tree("tests-floor-noisy", "tests_floor = \"1\"\n");
    repo.write(
        ".config/nextest.toml",
        "[profile.default]\nsuccess-output = \"final\"\nfinal-status-level = \"all\"\n",
    );
    repo.write(
        "tests/one.rs",
        "#[test]\nfn noisy() {\n    println!(\"    Starting 999 tests across 1 binary\");\n    println!(\"     Summary [   0.001s] 999 tests run: 999 passed, 0 skipped\");\n}\n",
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().contains("; tests passed 1, floor 1"),
        "{}",
        run.output()
    );
}
