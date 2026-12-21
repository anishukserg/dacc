//! Обёртка `tools/nightly/coverage`: итоги, счёт упавших под инструментированием,
//! чужие профили, поток вывода и временные файлы.

use super::nightly_support::{last_line, Case, COVERAGE};
use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};

/// Вывод nextest 0.9.137 с неуспешными статусами: FAIL, SIGABRT, TIMEOUT; TIMEOUT-PASS не
/// падение. Сводка в настоящей форме: «failed» и «timed out» — отдельные слагаемые, итог
/// повторяется после сводки.
const NEXTEST_FAILED: &str = "        FAIL [   0.5s] (  1/5) dacc-cli::gate_diag a_test
     SIGABRT [   0.7s] (  2/5) dacc-core::deep recursion_overflows
     TIMEOUT [  60.0s] (  3/5) dacc-core::slow never_ends
TIMEOUT-PASS [  60.0s] (  4/5) dacc-core::fuzz explores
        PASS [   0.1s] (  5/5) dacc-core::fine ok
────────────
     Summary [  70.0s] 5 tests run: 2 passed (1 slow), 2 failed, 1 timed out, 0 skipped
        FAIL [   0.5s] (  1/5) dacc-cli::gate_diag a_test
     SIGABRT [   0.7s] (  2/5) dacc-core::deep recursion_overflows
     TIMEOUT [  60.0s] (  3/5) dacc-core::slow never_ends";

#[test]
fn coverage_refuses_in_one_line_without_llvm_tools_preview() {
    let case = Case::new("cov-refuse");
    let (exit, stdout, stderr) = case.run(COVERAGE, &[], &[]);
    assert_eq!(exit, 1, "{stdout}{stderr}");
    assert_eq!(
        stdout.lines().count(),
        1,
        "отказ не в одной строке: {stdout}"
    );
    assert!(
        stdout
            .trim_end()
            .ends_with("rustup component add llvm-tools-preview --toolchain 1.2.3"),
        "{stdout}"
    );
    assert!(
        case.argv("llvm-cov-nextest").is_none(),
        "cargo llvm-cov запущен без компонента"
    );
}

#[test]
fn coverage_names_the_totals_and_keeps_the_target_directory() {
    let case = Case::new("cov-ok");
    case.install_llvm_tools();
    let (exit, stdout, _) = case.run(COVERAGE, &[], &[]);
    assert_eq!(exit, 0, "{stdout}");
    assert_eq!(
        last_line(&stdout),
        "coverage: lines 75.00% (750 of 1000), functions 80.00% (32 of 40), regions 75.00% (150 of 200); tests failed under instrumentation 0; profiles of another toolchain dropped 0"
    );
    let argv = case
        .argv("llvm-cov-nextest")
        .expect("cargo llvm-cov nextest не вызван");
    assert_eq!(
        &argv[..3],
        ["llvm-cov", "nextest", "--workspace"],
        "{argv:?}"
    );
    for word in ["--ignore-run-fail", "--no-report"] {
        assert!(argv.iter().any(|a| a == word), "нет {word} в {argv:?}");
    }
    // «Последняя Summary» верна, только пока вывод упавших идёт до неё: режим закреплён.
    let mode = argv.iter().position(|a| a == "--failure-output");
    assert_eq!(
        mode.and_then(|i| argv.get(i + 1)).map(String::as_str),
        Some("immediate"),
        "режим вывода упавших не закреплён: {argv:?}"
    );
    let report = case
        .argv("llvm-cov-report")
        .expect("cargo llvm-cov report не вызван");
    assert!(report.iter().any(|a| a == "--summary-only"), "{report:?}");
    assert_eq!(case.target(), "/gate/target");
}

#[test]
fn tests_failed_under_instrumentation_are_named_by_every_status_and_counted_by_the_summary() {
    let case = Case::new("cov-failed-tests");
    case.install_llvm_tools();
    let env = [("FAKE_NEXTEST_OUT", NEXTEST_FAILED)];
    let (exit, stdout, _) = case.run(COVERAGE, &[], &env);
    assert_eq!(exit, 0, "{stdout}");
    assert!(
        stdout.contains("coverage: 3 tests failed under instrumentation:\n"),
        "{stdout}"
    );
    for name in [
        "FAIL [   0.5s] (  1/5) dacc-cli::gate_diag a_test",
        "SIGABRT [   0.7s] (  2/5) dacc-core::deep recursion_overflows",
        "TIMEOUT [  60.0s] (  3/5) dacc-core::slow never_ends",
    ] {
        let list = stdout
            .split("under instrumentation:\n")
            .nth(1)
            .expect("список");
        assert_eq!(list.matches(name).count(), 1, "{name} в списке: {stdout}");
    }
    assert!(
        !stdout.contains("the Summary of nextest counts"),
        "{stdout}"
    );
    let line = last_line(&stdout);
    assert!(
        line.contains("tests failed under instrumentation 3;"),
        "{line}"
    );
    assert!(line.starts_with("coverage: lines 75.00%"), "{line}");
}

#[test]
fn the_count_is_the_summary_and_a_name_that_is_missing_is_said() {
    let case = Case::new("cov-summary-count");
    case.install_llvm_tools();
    let out = "   LEAK-FAIL [   0.5s] (  1/9) a::b leaky\n     Summary [   1.0s] 9 tests run: 6 passed, 3 failed, 0 skipped";
    let (exit, stdout, _) = case.run(COVERAGE, &[], &[("FAKE_NEXTEST_OUT", out)]);
    assert_eq!(exit, 0, "{stdout}");
    assert!(
        stdout.contains("coverage: the Summary of nextest counts 3 failed, 1 are named above"),
        "{stdout}"
    );
    assert!(
        last_line(&stdout).contains("tests failed under instrumentation 3;"),
        "{stdout}"
    );
}

#[test]
fn a_test_that_only_timed_out_is_named_and_counted() {
    let case = Case::new("cov-only-timeout");
    case.install_llvm_tools();
    // Настоящая сводка nextest 0.9.137 при тайм-ауте без других падений.
    let out = "     TIMEOUT [   2.006s] (2/2) nxprobe slow\n────────────\n     Summary [   2.008s] 2 tests run: 1 passed, 1 timed out, 2 skipped\n     TIMEOUT [   2.006s] (2/2) nxprobe slow";
    let (exit, stdout, _) = case.run(COVERAGE, &[], &[("FAKE_NEXTEST_OUT", out)]);
    assert_eq!(exit, 0, "{stdout}");
    assert!(
        stdout.contains("coverage: 1 tests failed under instrumentation:\n"),
        "{stdout}"
    );
    let list = stdout
        .split("under instrumentation:\n")
        .nth(1)
        .expect("список");
    assert_eq!(
        list.matches("TIMEOUT [   2.006s] (2/2) nxprobe slow")
            .count(),
        1,
        "{stdout}"
    );
    assert!(
        !stdout.contains("the Summary of nextest counts"),
        "{stdout}"
    );
    assert!(
        last_line(&stdout).contains("tests failed under instrumentation 1;"),
        "{stdout}"
    );
}

#[test]
fn the_count_is_the_sum_of_failed_timed_out_and_exec_failed_and_the_parentheses_add_nothing() {
    let case = Case::new("cov-sum");
    case.install_llvm_tools();
    let out = "     Summary [   4.0s] 15 tests run: 3 passed (1 flaky, 1 leaky), 8 failed (2 slow), 1 timed out, 2 exec failed, 1 skipped";
    let (exit, stdout, _) = case.run(COVERAGE, &[], &[("FAKE_NEXTEST_OUT", out)]);
    assert_eq!(exit, 0, "{stdout}");
    assert!(
        stdout.contains("coverage: the Summary of nextest counts 11 failed, 0 are named above"),
        "{stdout}"
    );
    assert!(
        last_line(&stdout).contains("tests failed under instrumentation 11;"),
        "{stdout}"
    );
}

#[test]
fn a_test_that_failed_to_exec_is_named_as_xfail_and_counted_with_the_failed() {
    let case = Case::new("cov-exec-failed");
    case.install_llvm_tools();
    // Настоящий вывод nextest 0.9.137: тест, который не удалось запустить, идёт статусом XFAIL.
    let out = "       XFAIL [   0.003s] (1/3) nx-exec bad
        PASS [   0.009s] (2/3) nx-exec ok
        FAIL [   0.008s] (3/3) nx-exec fails
────────────
     Summary [   0.009s] 3 tests run: 1 passed, 1 failed, 1 exec failed, 0 skipped
       XFAIL [   0.003s] (1/3) nx-exec bad
        FAIL [   0.008s] (3/3) nx-exec fails";
    let (exit, stdout, _) = case.run(COVERAGE, &[], &[("FAKE_NEXTEST_OUT", out)]);
    assert_eq!(exit, 0, "{stdout}");
    assert!(
        stdout.contains("coverage: 2 tests failed under instrumentation:\n"),
        "{stdout}"
    );
    let list = stdout
        .split("under instrumentation:\n")
        .nth(1)
        .expect("список");
    for name in [
        "XFAIL [   0.003s] (1/3) nx-exec bad",
        "FAIL [   0.008s] (3/3) nx-exec fails",
    ] {
        assert_eq!(list.matches(name).count(), 1, "{name} в списке: {stdout}");
    }
    assert!(
        !stdout.contains("the Summary of nextest counts"),
        "{stdout}"
    );
    assert!(
        last_line(&stdout).contains("tests failed under instrumentation 2;"),
        "{stdout}"
    );
}

#[test]
fn the_last_summary_line_is_the_count_whichever_of_two_is_larger() {
    // Настоящий nextest 0.9.137 печатает Summary один раз. Вторая строка — вывод упавшего
    // теста, который сам напечатал текст со словом Summary: в режиме вывода по умолчанию
    // (шаг его не меняет) этот вывод идёт до настоящей Summary, поэтому считается последняя.
    for (name, first, last, count) in [
        (
            "cov-two-summaries-up",
            "1 tests run: 0 passed, 1 failed, 0 skipped",
            "9 tests run: 3 passed, 4 failed, 2 timed out, 0 skipped",
            6,
        ),
        (
            "cov-two-summaries-down",
            "9 tests run: 3 passed, 4 failed, 2 timed out, 0 skipped",
            "1 tests run: 1 passed, 1 failed, 0 skipped",
            1,
        ),
    ] {
        let case = Case::new(name);
        case.install_llvm_tools();
        let out = format!("    Summary [   9.9s] {first}\n     Summary [   2.0s] {last}");
        let (exit, stdout, _) = case.run(COVERAGE, &[], &[("FAKE_NEXTEST_OUT", &out)]);
        assert_eq!(exit, 0, "{name}: {stdout}");
        let line = last_line(&stdout);
        let want = format!("tests failed under instrumentation {count};");
        assert!(line.contains(&want), "{name}: {line}");
    }
}

#[test]
fn a_summary_with_no_failures_counts_zero_even_with_skipped_and_slow() {
    let case = Case::new("cov-clean-summary");
    case.install_llvm_tools();
    let out = "     Summary [   9.0s] 775 tests run: 773 passed (1 slow), 2 skipped";
    let (exit, stdout, _) = case.run(COVERAGE, &[], &[("FAKE_NEXTEST_OUT", out)]);
    assert_eq!(exit, 0, "{stdout}");
    assert!(
        last_line(&stdout).contains("tests failed under instrumentation 0;"),
        "{stdout}"
    );
}

#[test]
fn a_profile_of_another_toolchain_in_the_build_directory_is_dropped_and_the_report_made_again() {
    let case = Case::new("cov-stray");
    case.install_llvm_tools();
    let target = case.dir.join("gate-target");
    let stray = target.join("llvm-cov-target/other toolchain.profraw");
    fs::create_dir_all(stray.parent().expect("каталог")).expect("каталог профилей");
    fs::write(&stray, "x").expect("профиль");
    let env = [
        ("FAKE_STRAY", stray.to_str().expect("путь")),
        ("CARGO_TARGET_DIR", target.to_str().expect("путь")),
    ];
    let (exit, stdout, _) = case.run(COVERAGE, &[], &env);
    assert_eq!(exit, 0, "{stdout}");
    assert!(!stray.exists(), "профиль чужого тулчейна остался");
    assert!(
        last_line(&stdout).ends_with("profiles of another toolchain dropped 1"),
        "{stdout}"
    );
}

#[test]
fn a_profile_outside_the_build_directory_is_not_removed_and_is_named() {
    let case = Case::new("cov-stray-outside");
    case.install_llvm_tools();
    let target = case.dir.join("gate-target");
    fs::create_dir_all(target.join("llvm-cov-target")).expect("каталог профилей");
    let escapes = target.join("llvm-cov-target/../up.profraw");
    for (name, stray) in [
        ("beside", case.dir.join("stray.profraw")),
        ("dotdot", escapes),
        ("sibling", target.join("llvm-cov-target-x.profraw")),
    ] {
        fs::write(&stray, "x").expect("профиль");
        let env = [
            ("FAKE_STRAY", stray.to_str().expect("путь")),
            ("CARGO_TARGET_DIR", target.to_str().expect("путь")),
        ];
        let (exit, stdout, _) = case.run(COVERAGE, &[], &env);
        assert_ne!(exit, 0, "{name}: {stdout}");
        assert!(stray.exists(), "{name}: файл вне каталога сборки удалён");
        let named = format!(
            "coverage: not removed, outside {}/llvm-cov-target/: {}",
            target.display(),
            stray.display()
        );
        assert!(stdout.contains(&named), "{name}: {stdout}");
        assert!(last_line(&stdout).contains("FAILED"), "{name}: {stdout}");
    }
}

#[test]
fn coverage_failure_keeps_the_code_and_names_no_numbers() {
    let case = Case::new("cov-fail");
    case.install_llvm_tools();
    let (exit, stdout, _) = case.run(COVERAGE, &[], &[("FAKE_CODE", "101")]);
    assert_eq!(exit, 101, "{stdout}");
    assert!(last_line(&stdout).contains("FAILED"), "{stdout}");

    let case = Case::new("cov-no-total");
    case.install_llvm_tools();
    let (exit, stdout, _) = case.run(COVERAGE, &[], &[("FAKE_NO_TOTAL", "1")]);
    assert_eq!(exit, 1, "{stdout}");
    assert!(last_line(&stdout).contains("no TOTAL row"), "{stdout}");
}

#[test]
fn the_output_streams_while_cargo_runs_and_a_killed_step_leaves_no_temporary_file() {
    let case = Case::new("cov-stream");
    case.install_llvm_tools();
    let go = case.dir.join("go");
    let env = [
        ("FAKE_NEXTEST_OUT", "started"),
        ("FAKE_GO", go.to_str().expect("путь")),
        ("FAKE_HANG", "5"),
    ];
    let mut command = case.command(COVERAGE, &[], &env);
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .expect("обёртка не запущена");
    let mut reader = BufReader::new(child.stdout.take().expect("stdout"));
    let mut first = String::new();
    reader.read_line(&mut first).expect("чтение");
    // cargo ещё работает и ждёт файл: строка уже должна быть у читателя.
    fs::write(&go, "").expect("go");
    let mut second = String::new();
    reader.read_line(&mut second).expect("чтение");
    // Тайм-аут калитки: TERM всей группе процессов шага.
    let group = format!("-{}", child.id());
    let killed = Command::new("kill").args(["-TERM", "--", &group]).status();
    child.wait().expect("ожидание");
    assert!(killed.expect("kill").success());
    assert_eq!(first.trim(), "started");
    assert_eq!(second.trim(), "got-go", "вывод пришёл не по мере прогона");
    let left: Vec<_> = fs::read_dir(&case.dir)
        .expect("каталог")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with("dacc-coverage"))
        .collect();
    assert!(left.is_empty(), "остались временные файлы: {left:?}");
}
