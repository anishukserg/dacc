//! Команда `cargo dacc digest` на выводе `cargo nextest run` (решение 71,
//! работа w-digest-nextest): упавший тест назван один раз с паникой и местом
//! (nextest повторяет FAIL в итоге и в каждой попытке), прошедшие и пропущенные
//! взяты из строки Summary, исходы без паники (TIMEOUT, SIGKILL, SIGSEGV,
//! SIGABRT, код выхода) названы своей причиной, а вывод самих тестов не
//! судится. Формы сняты с настоящего `cargo nextest run` 0.9.137 и с журналов
//! пилота A; профили default и quiet отличаются только наличием строк PASS.
#![expect(
    clippy::needless_raw_string_hashes,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]

mod common;

use common::json::parse;
use common::TempRepo;

fn digest(name: &str, log: &str) -> common::Run {
    let repo = TempRepo::new(name);
    repo.write("run.log", log);
    repo.tool(&["digest", "run.log"])
}

/// Профиль default: девять тестов, шесть упали без повторов. Падение с
/// паникой, падение с печатью в stderr, код выхода, SIGABRT, SIGKILL, TIMEOUT.
const DEFAULT_FAILED: &str = r"   Compiling probe v0.1.0 (/tmp/probe)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.67s
────────────
 Nextest run ID e064f07a-fb0d-4ac9-897e-c736dbc0ce50 with nextest profile: default
    Starting 9 tests across 2 binaries (1 test skipped)
        PASS [   0.015s] ( 1/9) probe tests::passes
        FAIL [   0.014s] ( 2/9) probe tests::boom_two
  stdout ───

    running 1 test
    test tests::boom_two ... FAILED

    failures:

    failures:
        tests::boom_two

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 11 filtered out; finished in 0.00s

  stderr ───

    thread 'tests::boom_two' (1143719) panicked at src/lib.rs:12:29:
    second panic
    note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

        FAIL [   0.013s] ( 3/9) probe tests::noisy_fail
  stdout ───

    running 1 test
    test fake ... FAILED
    test tests::noisy_fail ... FAILED

    failures:

    failures:
        tests::noisy_fail

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 11 filtered out; finished in 0.00s

  stderr ───
    src/b.rs:7:3: error[E0308]: printed by a failing test

    thread 'tests::noisy_fail' (1143728) panicked at src/lib.rs:19:133:
    noisy
    note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

        FAIL [   0.015s] ( 4/9) probe tests::exits
  stdout ───

    running 1 test

    (test failed with exit code 3)

        PASS [   0.025s] ( 5/9) probe tests::passes_two
     SIGABRT [   0.021s] ( 6/9) probe tests::abrt
  stdout ───

    running 1 test

    (test aborted with signal 6: SIGABRT)

        PASS [   0.010s] ( 7/9) probe::it it_passes
     SIGKILL [   0.024s] ( 8/9) probe tests::killed
  stdout ───

    running 1 test

    (test aborted with signal 9: SIGKILL)

        SLOW [>  1.000s] (───) probe tests::sleeps
 TERMINATING [>  2.000s] (───) probe tests::sleeps
     TIMEOUT [   2.009s] ( 9/9) probe tests::sleeps
  stdout ───

    running 1 test

    (test timed out)

────────────
     Summary [   2.010s] 9 tests run: 3 passed, 5 failed, 1 timed out, 1 skipped
        FAIL [   0.014s] ( 2/9) probe tests::boom_two
        FAIL [   0.013s] ( 3/9) probe tests::noisy_fail
        FAIL [   0.015s] ( 4/9) probe tests::exits
     SIGABRT [   0.021s] ( 6/9) probe tests::abrt
     SIGKILL [   0.024s] ( 8/9) probe tests::killed
     TIMEOUT [   2.009s] ( 9/9) probe tests::sleeps
error: test run failed
";

fn once(run: &common::Run, line: &str) {
    assert_eq!(
        run.stdout.matches(line).count(),
        1,
        "{line}\n{}",
        run.output()
    );
}

#[test]
fn a_failed_default_run_names_each_failed_test_once_with_its_cause() {
    let run = digest("digest-nx-default", DEFAULT_FAILED);
    assert_eq!(run.code, 1, "{}", run.output());
    // Один раз каждый, хотя итог повторяет все FAIL.
    once(
        &run,
        "failed probe tests::boom_two at src/lib.rs:12:29 — second panic\n",
    );
    once(
        &run,
        "failed probe tests::noisy_fail at src/lib.rs:19:133 — noisy\n",
    );
    once(
        &run,
        "failed probe tests::exits — test failed with exit code 3\n",
    );
    once(
        &run,
        "failed probe tests::abrt — test aborted with signal 6: SIGABRT\n",
    );
    once(
        &run,
        "failed probe tests::killed — test aborted with signal 9: SIGKILL\n",
    );
    once(
        &run,
        "failed probe tests::sleeps — TIMEOUT: test timed out\n",
    );
    assert_eq!(
        run.verdict(),
        "DIGEST FAILED: 6 failed tests",
        "{}",
        run.output()
    );
    // Прошедшие и пропущенные — из Summary; «passed 0» не печатается зря.
    assert!(
        run.stdout.contains("passed 3, skipped 1, suppressed "),
        "{}",
        run.output()
    );
    // Печать упавшего теста в stderr и итог nextest не стали ошибками.
    assert!(!run.stdout.contains("error["), "{}", run.output());
    assert!(!run.stdout.contains("test run failed"), "{}", run.output());
}

#[test]
fn the_machine_form_keeps_its_fields_and_fills_them() {
    let repo = TempRepo::new("digest-nx-json");
    repo.write("run.log", DEFAULT_FAILED);
    let run = repo.tool(&["digest", "run.log", "--format", "json"]);
    let outcome = parse(run.verdict());
    let digest = outcome.get("data").get("digest");
    assert_eq!(digest.get("failed_tests").number(), Some(6));
    assert_eq!(digest.get("passed").number(), Some(3));
    assert_eq!(digest.get("ignored").number(), Some(1));
    assert_eq!(digest.get("errors").number(), Some(0));
    let failed = digest.get("failed").list();
    assert_eq!(failed[0].keys(), ["name", "place", "detail"]);
    assert_eq!(failed[0].get("name").text(), "probe tests::boom_two");
    assert_eq!(failed[0].get("place").text(), "src/lib.rs:12:29");
}

/// Профиль quiet из журнала пилота A: ни одной строки PASS, только упавшие и итог.
const QUIET_FAILED: &str = r#"   Compiling helper v0.1.0 (/work/helper)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 12.54s
────────────
 Nextest run ID f4f9af81-dba5-41d4-861f-5f37cff3f9cf with nextest profile: quiet
    Starting 2 tests across 1 binary (708 tests skipped)
        FAIL [   0.015s] (1/2) helper::bin/audit decoder::tests::round_trip
  stdout ───

    running 1 test
    test decoder::tests::round_trip ... FAILED

    failures:

    failures:
        decoder::tests::round_trip

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 709 filtered out; finished in 0.00s

  stderr ───

    thread 'decoder::tests::round_trip' (4111787) panicked at helper/src/decoder.rs:247:13:
    assertion `left == right` failed: not byte-identical after a round-trip
    note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

        FAIL [   0.015s] (2/2) helper::bin/audit snapshot::tests::counts
  stdout ───

    running 1 test
    test snapshot::tests::counts ... FAILED

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 709 filtered out; finished in 0.00s

  stderr ───

    thread 'snapshot::tests::counts' (4111786) panicked at helper/src/snapshot.rs:1819:9:
    snapshot classification drifted
    note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

────────────
     Summary [   0.023s] 2 tests run: 0 passed, 2 failed, 708 skipped
        FAIL [   0.015s] (1/2) helper::bin/audit decoder::tests::round_trip
        FAIL [   0.015s] (2/2) helper::bin/audit snapshot::tests::counts
error: test run failed
"#;

const QUIET_GREEN: &str = r"    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.54s
────────────
 Nextest run ID 830d8cb0-7b6e-4f3a-970c-1ef3da6b4dad with nextest profile: quiet
    Starting 5003 tests across 102 binaries (94 tests skipped)
────────────
     Summary [  19.175s] 5003 tests run: 5003 passed, 94 skipped
";

#[test]
fn a_quiet_run_without_pass_lines_still_counts_and_names() {
    let run = digest("digest-nx-quiet", QUIET_FAILED);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains(
            "failed helper::bin/audit decoder::tests::round_trip at helper/src/decoder.rs:247:13 — assertion `left == right` failed: not byte-identical after a round-trip\n"
        ),
        "{}",
        run.output()
    );
    assert!(
        run.stdout
            .contains("failed helper::bin/audit snapshot::tests::counts at helper/src/snapshot.rs:1819:9 — snapshot classification drifted\n"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("passed 0, skipped 708, suppressed "),
        "{}",
        run.output()
    );
    assert_eq!(
        run.verdict(),
        "DIGEST FAILED: 2 failed tests",
        "{}",
        run.output()
    );

    let green = digest("digest-nx-quiet-green", QUIET_GREEN);
    assert_eq!(green.code, 0, "{}", green.output());
    assert!(
        green
            .stdout
            .contains("passed 5003, skipped 94, suppressed "),
        "{}",
        green.output()
    );
    assert_eq!(
        green.verdict(),
        "DIGEST OK (no errors; 5003 passed)",
        "{}",
        green.output()
    );
}

/// Повторы (`--retries`): метки попыток сокращены, не последняя попытка
/// отмечена `(─────)`, итог повторяет последние попытки, flaky прошёл.
const RETRIED: &str = r"────────────
 Nextest run ID 0b9b6e30-d846-4166-9b4d-11dc425bbe99 with nextest profile: retrying
    Starting 5 tests across 2 binaries (1 test skipped)
  TRY 1 FAIL [   0.007s] (─────) probe tests::flaky
  stdout ───

    running 1 test
    test tests::flaky ... FAILED

  stderr ───

    thread 'tests::flaky' (1145966) panicked at src/lib.rs:15:26:
    attempt one of flaky

  TRY 1 FAIL [   0.011s] (─────) probe tests::boom
  stdout ───

    running 1 test

  stderr ───

    thread 'tests::boom' (1145979) panicked at src/lib.rs:11:25:
    first attempt message

        PASS [   0.014s] ( 1/5) probe tests::passes
  TRY 2 PASS [   0.021s] ( 2/5) probe tests::flaky
  TRY 2 FAIL [   0.009s] ( 3/5) probe tests::boom
  stdout ───

    running 1 test

  stderr ───

    thread 'tests::boom' (1145989) panicked at src/lib.rs:11:25:
    final attempt message

  TRY 1 SEGV [   0.043s] (─────) probe tests::segv
  stdout ───

    running 1 test

    (test aborted with signal 11: SIGSEGV)

  TRY 2 SEGV [   0.009s] ( 4/5) probe tests::segv
  stdout ───

    running 1 test

    (test aborted with signal 11: SIGSEGV)

        LEAK [   0.221s] ( 5/5) probe tests::leaky
────────────
     Summary [   0.500s] 5 tests run: 3 passed (1 flaky, 1 leaky), 2 failed, 1 skipped
   FLAKY 2/2 [   0.021s] ( 2/5) probe tests::flaky
  TRY 2 FAIL [   0.009s] ( 3/5) probe tests::boom
  TRY 2 SEGV [   0.009s] ( 4/5) probe tests::segv
error: test run failed
";

#[test]
fn a_retried_test_is_named_once_by_its_last_attempt_and_a_flaky_one_not_at_all() {
    let run = digest("digest-nx-retries", RETRIED);
    assert_eq!(run.code, 1, "{}", run.output());
    once(
        &run,
        "failed probe tests::boom at src/lib.rs:11:25 — final attempt message\n",
    );
    once(
        &run,
        "failed probe tests::segv — test aborted with signal 11: SIGSEGV\n",
    );
    assert!(!run.stdout.contains("flaky"), "{}", run.output());
    assert!(!run.stdout.contains("leaky"), "{}", run.output());
    assert!(!run.stdout.contains("first attempt"), "{}", run.output());
    assert!(
        run.stdout.contains("passed 3, skipped 1, suppressed "),
        "{}",
        run.output()
    );
    assert_eq!(
        run.verdict(),
        "DIGEST FAILED: 2 failed tests",
        "{}",
        run.output()
    );
}

/// `--failure-output final`: блоки упавших стоят только после Summary.
const FINAL_OUTPUT: &str = r"────────────
 Nextest run ID 3a72bc38-ac30-448f-a286-5cb1ab2eecae with nextest profile: default
    Starting 3 tests across 1 binary (1 test skipped)
        FAIL [   0.004s] ( 1/3) probe tests::boom_two
     SIGABRT [   0.005s] ( 2/3) probe tests::abrt
        PASS [   0.006s] ( 3/3) probe tests::passes
────────────
     Summary [   0.007s] 3 tests run: 1 passed, 2 failed, 1 skipped
        FAIL [   0.004s] ( 1/3) probe tests::boom_two
  stdout ───

    running 1 test

  stderr ───

    thread 'tests::boom_two' (1151220) panicked at src/lib.rs:12:29:
    second panic

     SIGABRT [   0.005s] ( 2/3) probe tests::abrt
  stdout ───

    running 1 test

    (test aborted with signal 6: SIGABRT)

error: test run failed
";

#[test]
fn failure_output_that_comes_only_after_the_summary_still_gives_the_cause() {
    let run = digest("digest-nx-final", FINAL_OUTPUT);
    assert_eq!(run.code, 1, "{}", run.output());
    once(
        &run,
        "failed probe tests::boom_two at src/lib.rs:12:29 — second panic\n",
    );
    once(
        &run,
        "failed probe tests::abrt — test aborted with signal 6: SIGABRT\n",
    );
    assert!(
        run.stdout.contains("passed 1, skipped 1, suppressed "),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("test run failed"), "{}", run.output());
}
