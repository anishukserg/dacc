//! Шаг тестов калитки идёт через `cargo nextest run` (решение 74, работа
//! w-gate-nextest), а настройка дерева `.config/nextest.toml` принадлежит
//! проекту: её сроки и группы действуют, но вердикт она не меняет (решение 74:
//! одно дерево — один вердикт). Каждый флаг шага закреплён парой сценариев:
//! пробный крейт с настройкой, которая без флага дала бы ложный проход или
//! ложный отказ (этот файл), и точный argv, который видит подставной `cargo`
//! (`gate_nextest_tool`). Прогоны настоящие, на пробном крейте и настоящем
//! nextest.

mod common;

use common::gate_probe::{probe_real, refused_at_the_test_step, TWO};
use std::fs;

/// Тест, падающий при первой попытке и проходящий при любой следующей: след
/// первой попытки — файл рядом с деревом.
const FLAKY: &str = r#"use std::path::Path;

#[test]
fn flaky_once() {
    let marker = Path::new(env!("CARGO_MANIFEST_DIR")).join("flaky.marker");
    if marker.exists() {
        return;
    }
    std::fs::write(&marker, "first attempt").expect("marker is written");
    panic!("first attempt fails");
}
"#;

/// Тест, который спит дольше любого срока.
const SLEEPS: &str =
    "#[test]\nfn sleeps() {\n    std::thread::sleep(std::time::Duration::from_secs(120));\n}\n";

/// Два падающих теста в одном бинаре.
const TWO_FAILURES: &str = "#[test]\nfn boom_a() {\n    panic!(\"first failure\");\n}\n\n#[test]\nfn boom_b() {\n    panic!(\"second failure\");\n}\n";

#[test]
fn a_retry_in_the_tree_profile_does_not_turn_a_failure_into_a_pass() {
    // Без `--retries 0` тест упал бы, прошёл со второй попытки и стал бы FLAKY:
    // вердикт зелёный, хотя первая попытка красная.
    let repo = probe_real(
        "gate-nextest-retries",
        "",
        &[("tests/flaky.rs", FLAKY)],
        "[profile.default]\nretries = 2\n",
    );
    let run = repo.tool(&["gate"]);
    refused_at_the_test_step(&run);
    assert!(
        run.stdout.contains("failed probe::flaky flaky_once"),
        "{}",
        run.output()
    );
}

#[test]
fn a_retry_override_of_one_test_does_not_turn_a_failure_into_a_pass() {
    // Повтор, заданный на один тест через overrides, перекрывает профиль; флаг
    // перекрывает и его.
    let repo = probe_real(
        "gate-nextest-retries-override",
        "",
        &[("tests/flaky.rs", FLAKY)],
        "[[profile.default.overrides]]\nfilter = 'test(flaky_once)'\nretries = 3\n",
    );
    let run = repo.tool(&["gate"]);
    refused_at_the_test_step(&run);
    assert!(
        run.stdout.contains("failed probe::flaky flaky_once"),
        "{}",
        run.output()
    );
}

#[test]
fn a_default_filter_of_the_tree_does_not_drop_a_failing_test() {
    // Без `--ignore-default-filter` профиль молча выкинул бы `boom`, а `fine`
    // прошёл бы: ни ошибки, ни слова о выброшенном тесте в вердикте.
    let repo = probe_real(
        "gate-nextest-filter",
        "",
        &[("tests/two.rs", TWO)],
        "[profile.default]\ndefault-filter = \"not test(boom)\"\n",
    );
    let run = repo.tool(&["gate"]);
    refused_at_the_test_step(&run);
    assert!(
        run.stdout.contains("failed probe::two boom"),
        "{}",
        run.output()
    );
}

#[test]
fn a_profile_chosen_by_the_environment_does_not_leak_into_the_step() {
    // Профиль `ci` объявляет срок как проход, а профиль по умолчанию — как
    // отказ. `NEXTEST_PROFILE` выставляет и сам nextest в процессах тестов, и
    // вложенная калитка унаследовала бы его.
    let repo = probe_real(
        "gate-nextest-profile-env",
        "",
        &[("tests/slow.rs", SLEEPS)],
        "[profile.default]\nslow-timeout = { period = \"1s\", terminate-after = 1 }\n\n[profile.ci]\nslow-timeout = { period = \"1s\", terminate-after = 1, on-timeout = \"pass\" }\n",
    );
    let run = repo.tool_env(&["gate"], &[("NEXTEST_PROFILE", "ci")]);
    refused_at_the_test_step(&run);
    assert!(
        run.stdout.contains("failed probe::slow sleeps"),
        "{}",
        run.output()
    );
}

#[test]
fn the_time_limit_of_the_tree_acts_and_the_digest_names_the_timeout() {
    // Настройка дерева действует: срок в одну секунду убивает спящий тест.
    let repo = probe_real(
        "gate-nextest-timeout",
        "",
        &[("tests/slow.rs", SLEEPS)],
        "[profile.default]\nslow-timeout = { period = \"1s\", terminate-after = 1 }\n",
    );
    let run = repo.tool(&["gate"]);
    refused_at_the_test_step(&run);
    assert!(
        run.stdout.contains("failed probe::slow sleeps — TIMEOUT"),
        "{}",
        run.output()
    );
}

#[test]
fn quiet_output_levels_of_the_tree_do_not_hide_the_panic_place_from_the_digest() {
    // Журнал — договор калитки с digest: при `status-level = "none"` и
    // `failure-output = "never"` упавший назван без места паники и без причины.
    let repo = probe_real(
        "gate-nextest-levels",
        "",
        &[("tests/two.rs", TWO)],
        "[profile.default]\nstatus-level = \"none\"\nfinal-status-level = \"none\"\nfailure-output = \"never\"\n",
    );
    let run = repo.tool(&["gate"]);
    refused_at_the_test_step(&run);
    assert!(
        run.stdout
            .contains("failed probe::two boom at tests/two.rs:6:5 — must be seen"),
        "{}",
        run.output()
    );
}

#[test]
fn a_colored_log_is_still_read_by_the_digest() {
    // CARGO_TERM_COLOR=always красит и строки nextest, и вывод cargo в журнале
    // шага; digest срезает escape-последовательности до разбора.
    let repo = probe_real("gate-nextest-color", "", &[("tests/two.rs", TWO)], "");
    let run = repo.tool_env(&["gate"], &[("CARGO_TERM_COLOR", "always")]);
    refused_at_the_test_step(&run);
    assert!(
        run.stdout
            .contains("failed probe::two boom at tests/two.rs:6:5 — must be seen"),
        "{}",
        run.output()
    );
    let log = fs::read_to_string(repo.path("target/gate-tree/test.log")).expect("журнал шага");
    assert!(log.contains('\u{1b}'), "журнал шага не цветной: {log}");
}

#[test]
fn a_fail_fast_of_the_tree_does_not_stop_the_run_at_the_first_failure() {
    // Один поток и `fail-fast`: без `--no-fail-fast` второй провал не запустился
    // бы и остался неназванным.
    let repo = probe_real(
        "gate-nextest-fail-fast",
        "",
        &[("tests/failures.rs", TWO_FAILURES)],
        "[profile.default]\nfail-fast = true\ntest-threads = 1\n",
    );
    let run = repo.tool(&["gate"]);
    refused_at_the_test_step(&run);
    for name in ["boom_a", "boom_b"] {
        assert!(
            run.stdout
                .contains(&format!("failed probe::failures {name}")),
            "{name}\n{}",
            run.output()
        );
    }
}

#[test]
fn a_tree_without_tests_passes_the_test_step() {
    // nextest по умолчанию отказывает, когда тестов нет (код 4), а cargo test
    // проходит; калитка проекта без тестов не должна отказывать.
    let repo = probe_real("gate-nextest-no-tests", "", &[], "");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let log = fs::read_to_string(repo.path("target/gate-tree/test.log")).expect("журнал шага");
    assert!(log.contains("0 tests run"), "{log}");
}
