//! Команда `cargo dacc digest` на выводе `cargo nextest run`, граничные формы
//! (решение 71, работа w-digest-nextest): вывод самих тестов не судится (захват,
//! `--success-output`, `--no-capture`, `--no-output-indent`), недостающие имена
//! берутся из Summary, а собственные строки nextest — `error: test run failed`,
//! `error: no tests to run`, `error: command … exited with code`, обрыв без
//! Summary — читаются как производные или как корень. Формы сняты с настоящего
//! `cargo nextest run` 0.9.137.
#![expect(clippy::format_collect, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;

use common::TempRepo;

fn digest(name: &str, log: &str) -> common::Run {
    let repo = TempRepo::new(name);
    repo.write("run.log", log);
    repo.tool(&["digest", "run.log"])
}

fn once(run: &common::Run, line: &str) {
    assert_eq!(
        run.stdout.matches(line).count(),
        1,
        "{line}\n{}",
        run.output()
    );
}

#[test]
fn failures_the_summary_counts_but_the_log_does_not_name_are_kept() {
    // `--status-level none --final-status-level none`: ни одной строки теста.
    let run = digest(
        "digest-nx-unnamed",
        r"────────────
 Nextest run ID 11111111-2222-3333-4444-555555555555 with nextest profile: default
    Starting 4 tests across 1 binary
────────────
     Summary [   2.000s] 4 tests run: 1 passed, 2 failed, 1 timed out, 0 skipped
error: test run failed
",
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(
        run.stdout
            .matches("failed (not named in the log) — the Summary line counts it failed\n")
            .count(),
        3,
        "{}",
        run.output()
    );
    assert_eq!(
        run.verdict(),
        "DIGEST FAILED: 3 failed tests",
        "{}",
        run.output()
    );
}

#[test]
fn the_output_of_tests_is_not_judged_and_does_not_change_the_count() {
    // `--success-output immediate`: блок прошедшего теста печатает всё, что
    // похоже на диагностику, JSON cargo и вложенный прогон libtest.
    let run = digest(
        "digest-nx-guard",
        r#"────────────
 Nextest run ID 77a69832-65e1-479c-be2d-84812dae8f1a with nextest profile: default
    Starting 2 tests across 2 binaries (14 tests skipped)
        PASS [   0.013s] (1/2) probe tests::noisy_ok
  stdout ───

    running 1 test
    error[E0425]: cannot find value `zz` in this scope
    src/a.rs:10:5: error[E0425]: printed by a passing test
    warning: unused variable: `y`
    {"reason":"compiler-message","message":{"level":"error","rendered":"error: boom"}}
    ---- inner::a stdout ----
    running 3 tests
    test inner::a ... FAILED
    test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out;
    test tests::noisy_ok ... ok

    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 13 filtered out; finished in 0.00s

        PASS [   0.018s] (2/2) probe tests::quiet
────────────
     Summary [   0.032s] 2 tests run: 2 passed, 14 skipped
"#,
    );
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(!run.stdout.contains("E0425"), "{}", run.output());
    assert!(!run.stdout.contains("warning["), "{}", run.output());
    assert!(!run.stdout.contains("inner::a"), "{}", run.output());
    assert!(
        run.stdout.contains("passed 2, skipped 14, suppressed "),
        "{}",
        run.output()
    );
    assert_eq!(
        run.verdict(),
        "DIGEST OK (no errors; 2 passed)",
        "{}",
        run.output()
    );
}

#[test]
fn output_printed_live_with_no_capture_is_not_judged() {
    // `--no-capture`: вывод тестов идёт между строками START и итогом теста, и
    // паника стоит до строки FAIL, поэтому тест назван без места.
    let run = digest(
        "digest-nx-nocapture",
        r"────────────
 Nextest run ID a047d206-2eef-4edf-8056-81e8e6a25879 with nextest profile: default
    Starting 2 tests across 2 binaries (14 tests skipped)
       START [         ] (1/2) probe tests::boom_two

running 1 test

thread 'tests::boom_two' (1192012) panicked at src/lib.rs:12:29:
second panic
test tests::boom_two ... FAILED

failures:

failures:
    tests::boom_two

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 13 filtered out; finished in 0.00s

        FAIL [   0.014s] (1/2) probe tests::boom_two
       START [         ] (2/2) probe tests::noisy_ok

running 1 test
error[E0425]: cannot find value `zz` in this scope
src/a.rs:10:5: error[E0425]: printed by a passing test
test tests::noisy_ok ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 13 filtered out; finished in 0.00s

        PASS [   0.018s] (2/2) probe tests::noisy_ok
────────────
     Summary [   0.032s] 2 tests run: 1 passed, 1 failed, 14 skipped
        FAIL [   0.014s] (1/2) probe tests::boom_two
error: test run failed
",
    );
    assert_eq!(run.code, 1, "{}", run.output());
    once(&run, "failed probe tests::boom_two\n");
    assert!(!run.stdout.contains("E0425"), "{}", run.output());
    assert!(
        run.stdout.contains("passed 1, skipped 14, suppressed "),
        "{}",
        run.output()
    );
    assert_eq!(
        run.verdict(),
        "DIGEST FAILED: 1 failed test",
        "{}",
        run.output()
    );
}

#[test]
fn unindented_output_has_its_own_section_marks_and_is_still_read() {
    // `--no-output-indent`: метки секций `── stdout ──`, текст теста без отступа.
    let run = digest(
        "digest-nx-noindent",
        r"────────────
 Nextest run ID 64459c8f-ee5a-4f05-8ee5-e3ec62d8578e with nextest profile: default
    Starting 2 tests across 2 binaries (14 tests skipped)
     SIGABRT [   0.020s] (1/2) probe tests::abrt
── stdout ──

running 1 test

    (test aborted with signal 6: SIGABRT)

        FAIL [   0.028s] (2/2) probe tests::boom_two
── stdout ──

running 1 test
test tests::boom_two ... FAILED

failures:

failures:
    tests::boom_two

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 13 filtered out; finished in 0.00s

── stderr ──

thread 'tests::boom_two' (1192127) panicked at src/lib.rs:12:29:
second panic

────────────
     Summary [   0.028s] 2 tests run: 0 passed, 2 failed, 14 skipped
     SIGABRT [   0.020s] (1/2) probe tests::abrt
        FAIL [   0.028s] (2/2) probe tests::boom_two
error: test run failed
",
    );
    assert_eq!(run.code, 1, "{}", run.output());
    once(
        &run,
        "failed probe tests::abrt — test aborted with signal 6: SIGABRT\n",
    );
    once(
        &run,
        "failed probe tests::boom_two at src/lib.rs:12:29 — second panic\n",
    );
    assert_eq!(
        run.verdict(),
        "DIGEST FAILED: 2 failed tests",
        "{}",
        run.output()
    );
}

#[test]
fn a_build_that_failed_under_nextest_names_the_compiler_error_not_the_command() {
    // `--cargo-message-format=json`: сообщения компилятора идут JSON-строками, а
    // «error: command … exited with code 101» — итог самого nextest.
    let run = digest(
        "digest-nx-build-failed",
        r#"   Compiling probe v0.1.0 (/tmp/probe)
{"reason":"compiler-message","package_id":"p","message":{"level":"error","code":{"code":"E0425"},"rendered":"error[E0425]: cannot find function `missing_fn` in this scope\n --> src/lib.rs:1:26\n","spans":[{"file_name":"src/lib.rs","line_start":1,"column_start":26,"is_primary":true}]}}
error: could not compile `probe` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
{"reason":"build-finished","success":false}
error: command `/home/u/toolchains/1.99.1/bin/cargo test --no-run --message-format json` exited with code 101
"#,
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains(
            "error[E0425] src/lib.rs:1 cannot find function `missing_fn` in this scope\n"
        ),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("exited with code"), "{}", run.output());
    assert_eq!(run.verdict(), "DIGEST FAILED: 1 error", "{}", run.output());
}

#[test]
fn a_run_that_found_no_test_is_an_error_and_makes_no_claim_about_passed() {
    let run = digest(
        "digest-nx-no-tests",
        r"    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.02s
────────────
 Nextest run ID c44c0816-3292-40fc-b4f3-3f6f693bd7e6 with nextest profile: default
    Starting 0 tests across 2 binaries (16 tests skipped)
────────────
     Summary [   0.000s] 0 tests run: 0 passed, 16 skipped
error: no tests to run
(hint: use `--no-tests` to customize)
",
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("error[-] no tests to run\n"),
        "{}",
        run.output()
    );
    // Пропущенные — не прошедшие тесты: «passed 0» о пустом прогоне не печатается.
    assert!(!run.stdout.contains("passed 0"), "{}", run.output());
    assert_eq!(run.verdict(), "DIGEST FAILED: 1 error", "{}", run.output());
}

#[test]
fn a_run_stopped_by_the_first_failure_names_it_and_keeps_the_warning_of_nextest() {
    let run = digest(
        "digest-nx-fail-fast",
        r"────────────
 Nextest run ID 511a8dd5-cea3-4f72-8fc1-e3b84547f20a with nextest profile: default
    Starting 5 tests across 2 binaries (11 tests skipped)
        FAIL [   0.007s] (1/5) probe tests::boom
  stdout ───

    running 1 test
    test tests::boom ... FAILED

  stderr ───

    thread 'tests::boom' (1151140) panicked at src/lib.rs:11:25:
    deliberate mismatch

  Cancelling due to test failure: 
────────────
     Summary [   0.008s] 1/5 tests run: 0 passed, 1 failed, 11 skipped
        FAIL [   0.007s] (1/5) probe tests::boom
warning: 4/5 tests were not run due to test failure (run with --no-fail-fast to run all tests, or run with --max-fail)
error: test run failed
",
    );
    assert_eq!(run.code, 1, "{}", run.output());
    once(
        &run,
        "failed probe tests::boom at src/lib.rs:11:25 — deliberate mismatch\n",
    );
    assert!(
        run.stdout
            .contains("warning[-] 4/5 tests were not run due to test failure"),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("Cancelling"), "{}", run.output());
    assert_eq!(
        run.verdict(),
        "DIGEST FAILED: 1 failed test",
        "{}",
        run.output()
    );
}

#[test]
fn a_run_cut_before_its_summary_is_an_error_and_not_a_clean_log() {
    let run = digest(
        "digest-nx-cut",
        r"────────────
 Nextest run ID 11111111-2222-3333-4444-555555555555 with nextest profile: default
    Starting 3 tests across 1 binary
        PASS [   0.015s] (1/3) probe tests::passes
",
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("a nextest run ended without a `Summary` line"),
        "{}",
        run.output()
    );
    // Без Summary прошедшие считаются по строкам.
    assert!(
        run.stdout.contains("passed 1, skipped 0, suppressed "),
        "{}",
        run.output()
    );
}

#[test]
fn the_same_test_name_in_two_binaries_is_two_failures_and_two_runs_add_up() {
    let run = digest(
        "digest-nx-two",
        r"────────────
 Nextest run ID 11111111-2222-3333-4444-555555555555 with nextest profile: default
    Starting 3 tests across 2 binaries
        FAIL [   0.007s] (1/3) a tests::same
  stderr ───

    thread 'tests::same' (1) panicked at a/src/lib.rs:1:1:
    in a

        FAIL [   0.007s] (2/3) b tests::same
  stderr ───

    thread 'tests::same' (2) panicked at b/src/lib.rs:2:2:
    in b

        PASS [   0.007s] (3/3) b tests::fine
────────────
     Summary [   0.010s] 3 tests run: 1 passed, 2 failed, 0 skipped
        FAIL [   0.007s] (1/3) a tests::same
        FAIL [   0.007s] (2/3) b tests::same
error: test run failed
────────────
 Nextest run ID 66666666-2222-3333-4444-555555555555 with nextest profile: default
    Starting 2 tests across 1 binary
        PASS [   0.007s] (1/2) a tests::one
        PASS [   0.007s] (2/2) a tests::two
────────────
     Summary [   0.010s] 2 tests run: 2 passed, 3 skipped
",
    );
    assert_eq!(run.code, 1, "{}", run.output());
    once(&run, "failed a tests::same at a/src/lib.rs:1:1 — in a\n");
    once(&run, "failed b tests::same at b/src/lib.rs:2:2 — in b\n");
    assert!(
        run.stdout.contains("passed 3, skipped 3, suppressed "),
        "{}",
        run.output()
    );
}

#[test]
fn colour_and_a_ci_time_prefix_do_not_hide_the_structure() {
    // `--color always`: слова и имена в обёртке ESC[…m; CI ставит время на каждую
    // строку. Выравнивание строк состояния при этом сохраняется.
    let coloured = "\
\u{1b}[1m\u{1b}[92m    Finished\u{1b}[0m `test` profile [unoptimized + debuginfo] target(s) in 0.03s
────────────
\u{1b}[32;1m Nextest run\u{1b}[0m ID \u{1b}[1m77a69832-65e1-479c-be2d-84812dae8f1a\u{1b}[0m with nextest profile: \u{1b}[1mdefault\u{1b}[0m
\u{1b}[32;1m    Starting\u{1b}[0m \u{1b}[1m2\u{1b}[0m tests across \u{1b}[1m1\u{1b}[0m binary
\u{1b}[32;1m        PASS\u{1b}[0m [   0.013s] (1/2) \u{1b}[35;1mprobe\u{1b}[0m \u{1b}[36mtests\u{1b}[0m\u{1b}[36m::\u{1b}[0m\u{1b}[34;1mfine\u{1b}[0m
\u{1b}[31;1m        FAIL\u{1b}[0m [   0.013s] (2/2) \u{1b}[35;1mprobe\u{1b}[0m \u{1b}[36mtests\u{1b}[0m\u{1b}[36m::\u{1b}[0m\u{1b}[34;1mboom_two\u{1b}[0m
\u{1b}[31;1m \u{1b}[0m \u{1b}[31;1mstderr\u{1b}[0m \u{1b}[31;1m───\u{1b}[0m

    \u{1b}[0m\u{1b}[31;1mthread 'tests::boom_two' (1191883) panicked at src/lib.rs:12:29:\u{1b}[0m
    \u{1b}[31;1msecond panic\u{1b}[0m

────────────
\u{1b}[31;1m     Summary\u{1b}[0m [   0.016s] \u{1b}[1m2\u{1b}[0m tests run: \u{1b}[1m1\u{1b}[0m \u{1b}[32;1mpassed\u{1b}[0m, \u{1b}[1m1\u{1b}[0m \u{1b}[31;1mfailed\u{1b}[0m, \u{1b}[1m14\u{1b}[0m \u{1b}[33;1mskipped\u{1b}[0m
\u{1b}[31;1m        FAIL\u{1b}[0m [   0.013s] (2/2) \u{1b}[35;1mprobe\u{1b}[0m \u{1b}[36mtests\u{1b}[0m\u{1b}[36m::\u{1b}[0m\u{1b}[34;1mboom_two\u{1b}[0m
\u{1b}[31;1merror\u{1b}[0m: test run failed
";
    let run = digest("digest-nx-colour", coloured);
    assert_eq!(run.code, 1, "{}", run.output());
    once(
        &run,
        "failed probe tests::boom_two at src/lib.rs:12:29 — second panic\n",
    );
    assert!(
        run.stdout.contains("passed 1, skipped 14, suppressed "),
        "{}",
        run.output()
    );

    let stamped: String = coloured
        .lines()
        .map(|line| format!("2026-11-01T12:00:00.1234567Z {line}\n"))
        .collect();
    let ci = digest("digest-nx-ci-prefix", &stamped);
    assert_eq!(ci.code, 1, "{}", ci.output());
    once(
        &ci,
        "failed probe tests::boom_two at src/lib.rs:12:29 — second panic\n",
    );
}
