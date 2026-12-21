//! Команда `cargo dacc digest` на выводе `cargo nextest run`, границы прогона
//! (решение 71, работа w-digest-nextest): прогон без строки с идентификатором,
//! второй прогон в том же журнале, оборванный прогон, итог с блоками прошедших
//! тестов (`--success-output final`), чужой заголовок внутри прогона libtest и
//! каталог журналов, где всё пропущено. Формы сняты с настоящего `cargo nextest
//! run` 0.9.137.

use crate::common;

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
fn a_run_with_no_run_id_line_and_a_run_after_a_summary_start_from_their_starting_line() {
    // Старый nextest не печатает строку с идентификатором прогона, а второй
    // прогон в том же журнале может начаться сразу после итога первого.
    let run = digest(
        "digest-nx-starting",
        r"    Starting 3 tests across 1 binary
        FAIL [   0.007s] (1/3) a tests::one
  stderr ───

    thread 'tests::one' (1) panicked at a/src/lib.rs:1:1:
    first run

        PASS [   0.007s] (2/3) a tests::two
        PASS [   0.007s] (3/3) a tests::three
────────────
     Summary [   0.010s] 3 tests run: 2 passed, 1 failed, 0 skipped
        FAIL [   0.007s] (1/3) a tests::one
    Starting 2 tests across 1 binary
        FAIL [   0.007s] (1/2) b tests::four
  stderr ───

    thread 'tests::four' (2) panicked at b/src/lib.rs:2:2:
    second run

        PASS [   0.007s] (2/2) b tests::five
────────────
     Summary [   0.010s] 2 tests run: 1 passed, 1 failed, 4 skipped
        FAIL [   0.007s] (1/2) b tests::four
error: test run failed
",
    );
    assert_eq!(run.code, 1, "{}", run.output());
    once(
        &run,
        "failed a tests::one at a/src/lib.rs:1:1 — first run\n",
    );
    once(
        &run,
        "failed b tests::four at b/src/lib.rs:2:2 — second run\n",
    );
    assert!(
        run.stdout.contains("passed 3, skipped 4, suppressed "),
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

#[test]
fn a_second_run_id_before_a_summary_closes_the_cut_run_as_an_error() {
    let run = digest(
        "digest-nx-cut-then-run",
        r"────────────
 Nextest run ID 11111111-2222-3333-4444-555555555555 with nextest profile: default
    Starting 3 tests across 1 binary
        PASS [   0.015s] (1/3) probe tests::passes
────────────
 Nextest run ID 66666666-2222-3333-4444-555555555555 with nextest profile: default
    Starting 1 test across 1 binary
        PASS [   0.015s] (1/1) probe tests::again
────────────
     Summary [   0.020s] 1 test run: 1 passed, 0 skipped
",
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(
        run.stdout
            .matches("error[-] a nextest run ended without a `Summary` line")
            .count(),
        1,
        "{}",
        run.output()
    );
    // Прошедшие первого прогона — по строкам, второго — по его Summary.
    assert!(
        run.stdout.contains("passed 2, skipped 0, suppressed "),
        "{}",
        run.output()
    );
}

#[test]
fn the_final_part_with_blocks_of_passed_tests_is_not_read_as_a_log() {
    // `--success-output final --final-status-level pass`: после Summary стоят
    // строки всех тестов, у прошедших — блоки с протоколом libtest и всем, что
    // тест напечатал; пропущенные помечены SKIP без номера.
    let run = digest(
        "digest-nx-final-passed",
        r"────────────
 Nextest run ID 52438eda-d97a-4396-9e5b-cc2eaccfc88d with nextest profile: default
    Starting 3 tests across 2 binaries (2 tests skipped)
        PASS [   0.004s] (1/3) probe tests::noisy_ok
        FAIL [   0.006s] (2/3) probe tests::boom_two
  stderr ───

    thread 'tests::boom_two' (1366902) panicked at src/lib.rs:12:29:
    second panic

        PASS [   0.011s] (3/3) probe::it it_passes
────────────
     Summary [   0.018s] 3 tests run: 2 passed, 1 failed, 2 skipped
        PASS [   0.004s] (1/3) probe tests::noisy_ok
  stdout ───

    running 1 test
    error[E0425]: cannot find value `zz` in this scope
    src/a.rs:10:5: error[E0425]: printed by a passing test
    test tests::noisy_ok ... ok

    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 13 filtered out; finished in 0.00s


        PASS [   0.011s] (3/3) probe::it it_passes
  stdout ───

    running 1 test
    test it_passes ... ok

    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.01s


        SKIP [         ] (───) probe tests::abrt
        SKIP [         ] (───) probe tests::boom
        FAIL [   0.006s] (2/3) probe tests::boom_two
error: test run failed
",
    );
    assert_eq!(run.code, 1, "{}", run.output());
    once(
        &run,
        "failed probe tests::boom_two at src/lib.rs:12:29 — second panic\n",
    );
    assert!(!run.stdout.contains("E0425"), "{}", run.output());
    // 37 строк журнала; свёрнуты 18: черта перед заголовком (вне прогона она
    // ничья), заголовок секции упавшего, все строки итога прошедших (повторы,
    // блоки, SKIP) и повтор упавшего с итогом nextest.
    assert!(
        run.stdout
            .contains("passed 2, skipped 2, suppressed 18 of 37 lines in 1 file"),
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
fn a_nextest_header_printed_inside_a_libtest_run_is_the_output_of_that_test() {
    // `cargo test -- --nocapture` для теста, который сам запускает nextest:
    // чужой заголовок и итог не уводят счёт и не прячут итог libtest.
    let run = digest(
        "digest-nx-inside-libtest",
        r"running 1 test
 Nextest run ID 11111111-2222-3333-4444-555555555555 with nextest profile: default
    Starting 9 tests across 1 binary
        FAIL [   0.007s] (1/9) inner tests::deep
     Summary [   0.010s] 9 tests run: 8 passed, 1 failed, 0 skipped
test tests::outer ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;
",
    );
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(!run.stdout.contains("inner"), "{}", run.output());
    assert_eq!(
        run.verdict(),
        "DIGEST OK (no errors; 1 passed)",
        "{}",
        run.output()
    );
}

#[test]
fn a_directory_of_runs_that_skipped_everything_names_no_test() {
    let repo = TempRepo::new("digest-nx-dir-skipped");
    let skipped = r"────────────
 Nextest run ID c44c0816-3292-40fc-b4f3-3f6f693bd7e6 with nextest profile: default
    Starting 0 tests across 2 binaries (16 tests skipped)
────────────
     Summary [   0.000s] 0 tests run: 0 passed, 16 skipped
";
    repo.write("reports/a.log", skipped);
    repo.write("reports/b.log", skipped);
    let run = repo.tool(&["digest", "reports"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(!run.stdout.contains("passed"), "{}", run.output());
    assert_eq!(run.verdict(), "DIGEST OK (no errors)", "{}", run.output());
    // Счёт пропущенных при этом в машинной форме на месте: 16 + 16.
    let json = repo.tool(&["digest", "reports", "--format", "json"]);
    assert!(json.stdout.contains("\"ignored\":32"), "{}", json.output());
}

#[test]
fn every_folded_line_of_a_nextest_run_is_counted_once() {
    // 20 строк: свёрнуты 8 — черта перед заголовком (вне прогона она ничья),
    // заголовок секции stdout, две строки протокола libtest в ней, заголовок
    // секции stderr, заметка о бэктрейсе, повтор упавшего в итоге и «error: test
    // run failed». Названы или посчитаны: заголовок прогона, Starting, черты
    // внутри прогона, Summary, строки состояния, место и суть паники.
    let run = digest(
        "digest-nx-suppressed",
        r"────────────
 Nextest run ID 11111111-2222-3333-4444-555555555555 with nextest profile: default
    Starting 2 tests across 1 binary
        FAIL [   0.007s] (1/2) probe tests::boom
  stdout ───

    running 1 test
    test tests::boom ... FAILED

  stderr ───

    thread 'tests::boom' (1) panicked at src/lib.rs:11:25:
    deliberate mismatch
    note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

        PASS [   0.015s] (2/2) probe tests::passes
────────────
     Summary [   0.025s] 2 tests run: 1 passed, 1 failed, 0 skipped
        FAIL [   0.007s] (1/2) probe tests::boom
error: test run failed
",
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("passed 1, skipped 0, suppressed 8 of 20 lines in 1 file"),
        "{}",
        run.output()
    );
}

#[test]
fn what_follows_the_final_part_is_read_as_an_ordinary_log_again() {
    // `cargo nextest run; cargo clippy` в одном журнале: после итога nextest
    // идёт ошибка rustc, чья строка спана с двузначным номером строки начинается
    // с двух пробелов, как блок итога. Она принадлежит ошибке, а не nextest.
    let run = digest(
        "digest-nx-then-rustc",
        r"────────────
 Nextest run ID 11111111-2222-3333-4444-555555555555 with nextest profile: default
    Starting 1 test across 1 binary
        FAIL [   0.007s] (1/1) probe tests::boom
  stderr ───

    thread 'tests::boom' (1) panicked at src/lib.rs:11:25:
    deliberate mismatch

────────────
     Summary [   0.025s] 1 test run: 0 passed, 1 failed, 0 skipped
        FAIL [   0.007s] (1/1) probe tests::boom
error: test run failed
error[E0308]: mismatched types
  --> src/lib.rs:12:5
",
    );
    assert_eq!(run.code, 1, "{}", run.output());
    once(&run, "error[E0308] src/lib.rs:12 mismatched types\n");
    assert_eq!(
        run.verdict(),
        "DIGEST FAILED: 1 error, 1 failed test",
        "{}",
        run.output()
    );
}
