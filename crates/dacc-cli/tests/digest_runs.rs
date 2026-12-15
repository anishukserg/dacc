//! Команда `cargo dacc digest` на прогонах libtest в живых формах (решение 71,
//! работа w-digest-reader): сводка, называющая провал без строк `FAILED`,
//! оборванный прогон, вывод теста внутри прогона, список `failures:`, суффиксы
//! имён doctest. Каждая форма снята с настоящих `cargo test`, а не придумана.
#![expect(clippy::format_collect, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;

use common::TempRepo;

/// Живая форма `cargo test -- --nocapture --test-threads=1`, только stdout:
/// «FAILED» стоит отдельной строкой, блоков `---- stdout ----` нет, имя упавшего
/// видно лишь в сводном списке, а сводка сама называет «1 failed».
const NOCAPTURE_LOG: &str = "\
\n\
running 2 tests\n\
test tests::a_passes ... ok\n\
test tests::b_fails ... about to fail\n\
FAILED\n\
\n\
failures:\n\
\n\
failures:\n\
\x20   tests::b_fails\n\
\n\
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";

#[test]
fn a_summary_that_counts_a_failure_is_not_read_as_clean() {
    let repo = TempRepo::new("digest-summary-failed");
    repo.write("nocapture.log", NOCAPTURE_LOG);
    let run = repo.tool(&["digest", "nocapture.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 1 failed test"),
        "{}",
        run.output()
    );
    // Имя берётся из списка `failures:`, а не подписывается «не названо».
    assert!(
        run.stdout.contains("failed tests::b_fails") && !run.stdout.contains("not named"),
        "{}",
        run.output()
    );
}

#[test]
fn a_summary_failure_no_line_names_is_counted_and_labelled() {
    let repo = TempRepo::new("digest-summary-unnamed");
    // Ни строки FAILED, ни блока, ни списка: имя журнал не назвал вовсе.
    repo.write(
        "bare.log",
        "running 1 test\ntest t ... about to fail\n\
         test result: FAILED. 0 passed; 1 failed; 0 ignored;\n",
    );
    let run = repo.tool(&["digest", "bare.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("(not named in the log)"),
        "{}",
        run.output()
    );
}

#[test]
fn a_run_cut_before_its_summary_is_not_read_as_clean() {
    let repo = TempRepo::new("digest-unfinished-run");
    // `cargo test --message-format=json > run.json` при SIGABRT: в stdout
    // остались артефакты, заголовок прогона и первая строка теста, сводки нет.
    repo.write(
        "run.json",
        "{\"reason\":\"build-finished\",\"success\":true}\n\
         \nrunning 2 tests\ntest tests::passes ... ok\n",
    );
    let run = repo.tool(&["digest", "run.json"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 1 error"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("without a `test result:` summary"),
        "{}",
        run.output()
    );
}

#[test]
fn a_green_run_whose_test_prints_error_lines_stays_clean() {
    let repo = TempRepo::new("digest-printed-error");
    // `--nocapture`: тест печатает «error:»/«warning:» и проходит — это вывод
    // теста внутри прогона, а не заголовок ошибки компилятора.
    repo.write(
        "green.log",
        "running 1 test\ntest tests::quiet ... checking inputs\n\
         error: input file missing (expected here)\n\
         warning: falling back to defaults\nok\n\n\
         test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n",
    );
    let run = repo.tool(&["digest", "green.log"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST OK (no errors; 1 passed)"),
        "{}",
        run.output()
    );
}

#[test]
fn doctest_name_suffixes_do_not_double_the_failures() {
    let repo = TempRepo::new("digest-doctest-suffixes");
    // Живая форма `cargo test --doc`: в строке `test` стоит суффикс режима
    // («- compile», «- compile fail»), в заголовке блока и в списке его нет.
    repo.write(
        "doc.log",
        "running 3 tests\n\
         test src/lib.rs - f (line 5) - compile ... FAILED\n\
         test src/lib.rs - f (line 1) - compile fail ... FAILED\n\
         test src/lib.rs - f (line 9) ... FAILED\n\
         \nfailures:\n\n\
         ---- src/lib.rs - f (line 5) stdout ----\nerror[E0308]: mismatched types\n\n\
         ---- src/lib.rs - f (line 1) stdout ----\n\
         Test compiled successfully, but it's marked `compile_fail`.\n\n\
         ---- src/lib.rs - f (line 9) stdout ----\n\
         Test executable succeeded, but it's marked `should_panic`.\n\n\
         failures:\n    src/lib.rs - f (line 1)\n    src/lib.rs - f (line 5)\n    src/lib.rs - f (line 9)\n\n\
         test result: FAILED. 0 passed; 3 failed; 0 ignored;\n",
    );
    let run = repo.tool(&["digest", "doc.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 3 failed tests"),
        "{}",
        run.output()
    );
}

#[test]
fn a_child_cargo_run_by_a_test_is_test_output_not_ours() {
    let repo = TempRepo::new("digest-child-cargo");
    // Тест запускает дочерний cargo с унаследованным stdio: его вывод минует
    // захват libtest и ложится в журнал внутри прогона — с ошибкой компиляции,
    // итогом «could not compile» и собственным прогоном «running 2 tests». Это
    // вывод родительского теста: зелёный прогон остаётся зелёным, а счёт
    // вложенного прогона не прибавляется к родительскому.
    repo.write(
        "child.log",
        "running 1 test\ntest tests::runs_child ... \
         \x20  Compiling fixture v0.1.0 (/tmp/f)\n\
         error[E0308]: mismatched types\n --> src/lib.rs:1:23\n\
         error: could not compile `fixture` (lib) due to 1 previous error\n\
         \nrunning 2 tests\ntest a ... ok\ntest b ... FAILED\n\
         \nfailures:\n\n---- b stdout ----\n\
         thread 'b' (9) panicked at src/lib.rs:4:5:\nexpected\n\n\
         failures:\n    b\n\n\
         test result: FAILED. 1 passed; 1 failed; 0 ignored;\n\
         error: test failed, to rerun pass `--lib`\n\
         \x20  Compiling second v0.1.0 (/tmp/s)\n\
         error[E0277]: cannot add `&str` to `usize`\n --> src/lib.rs:8:1\n\
         error: could not compile `second` (lib) due to 1 previous error\n\
         ok\n\n\
         test result: ok. 1 passed; 0 failed; 0 ignored;\n",
    );
    let run = repo.tool(&["digest", "child.log"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST OK (no errors; 1 passed)"),
        "{}",
        run.output()
    );
}

#[test]
fn the_names_of_one_run_do_not_fill_the_failures_of_another() {
    let repo = TempRepo::new("digest-list-per-run");
    // Первый прогон зелёный и печатает отчёт со строкой `failures:`; второй
    // красный (`--nocapture`), его имя — только в списке. Место красного
    // прогона не занимает имя из отчёта соседа.
    repo.write(
        "two.log",
        "running 1 test\ntest tests::report ... report\nfailures:\n\
         \x20   - flaky_case_7\nok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored;\n\n\
         running 1 test\ntest tests::b_fails ... boom\nFAILED\n\nfailures:\n\n\
         failures:\n\x20   tests::b_fails\n\n\
         test result: FAILED. 0 passed; 1 failed; 0 ignored;\n",
    );
    let run = repo.tool(&["digest", "two.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("failed tests::b_fails") && !run.stdout.contains("flaky_case_7"),
        "{}",
        run.output()
    );
}

#[test]
fn only_an_indented_line_is_a_name_in_the_failures_list() {
    let repo = TempRepo::new("digest-list-indent");
    // Тест печатает «failures:» и строку без отступа; настоящий список — ниже,
    // с отступом libtest. Строка без отступа именем не становится.
    repo.write(
        "indent.log",
        "running 1 test\ntest tests::b ... about to fail\nfailures:\n\
         unindented report line\nFAILED\n\nfailures:\n\nfailures:\n\x20   tests::b\n\n\
         test result: FAILED. 0 passed; 1 failed; 0 ignored;\n",
    );
    let run = repo.tool(&["digest", "indent.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("failed tests::b") && !run.stdout.contains("unindented"),
        "{}",
        run.output()
    );
}

#[test]
fn an_expected_compile_error_printed_by_a_passing_doctest_is_not_a_failure() {
    let repo = TempRepo::new("digest-compile-fail-nocapture");
    // `cargo test --doc -- --nocapture`: rustdoc печатает ожидаемую ошибку
    // прошедшего `compile_fail`-примера прямо в прогон.
    repo.write(
        "doc.log",
        "   Doc-tests v3\n\nrunning 1 test\n\
         error[E0308]: mismatched types\n --> src/lib.rs:2:14\n  |\n\
         2 | let x: u32 = \"not a number\";\n  |        ---   ^^^^^^^^^^^^^^ expected `u32`, found `&str`\n\n\
         error: aborting due to 1 previous error\n\n\
         For more information about this error, try `rustc --explain E0308`.\n\
         test src/lib.rs - f (line 1) - compile fail ... ok\n\n\
         test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n",
    );
    let run = repo.tool(&["digest", "doc.log"]);
    assert_eq!(run.code, 0, "{}", run.output());
}

#[test]
fn a_crashed_run_does_not_hide_the_errors_that_follow_it() {
    let repo = TempRepo::new("digest-crash-then-errors");
    // Два шага в одном файле: тестовый бинарник упал по сигналу, cargo сказал
    // об этом, дальше идёт сборка с настоящими ошибками.
    repo.write(
        "steps.log",
        "running 2 tests\ntest tests::passes ... ok\n\
         error: test failed, to rerun pass `--lib`\n\n\
         Caused by:\n  process didn't exit successfully: `/tmp/x/deps/x-1af` \
         (signal: 6, SIGABRT: process abort signal)\n\n\
         error[E0308]: mismatched types\n --> src/lib.rs:5:18\n\
         error[E0277]: cannot add `&str` to `usize`\n --> src/lib.rs:8:1\n",
    );
    let run = repo.tool(&["digest", "steps.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("error[E0308] src/lib.rs:5")
            && run.stdout.contains("error[E0277] src/lib.rs:8"),
        "{}",
        run.output()
    );
}

#[test]
fn a_printed_failures_list_is_not_taken_for_failed_tests() {
    let repo = TempRepo::new("digest-printed-failures");
    // Зелёный тест печатает отчёт со строкой `failures:` и отступом, как у
    // списка libtest; сводка говорит «0 failed» — имена ей не верят.
    repo.write(
        "yaml.log",
        "running 1 test\ntest tests::prints_a_report ... report\nfailures:\n\
         \x20   - checks.a\n\x20   - checks.b\nok\n\n\
         test result: ok. 1 passed; 0 failed; 0 ignored;\n",
    );
    let run = repo.tool(&["digest", "yaml.log"]);
    assert_eq!(run.code, 0, "{}", run.output());
}

#[test]
fn time_prefixes_keep_the_indent_of_the_failures_list() {
    let repo = TempRepo::new("digest-prefixed-list");
    let prefixed: String = NOCAPTURE_LOG
        .lines()
        .map(|line| format!("2026-10-31T12:34:56.1234567Z {line}\n"))
        .collect();
    repo.write("ci.log", &prefixed);
    let run = repo.tool(&["digest", "ci.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("failed tests::b_fails"),
        "{}",
        run.output()
    );
}

#[test]
fn a_crash_then_another_run_keeps_the_details_of_the_second() {
    let repo = TempRepo::new("digest-crash-then-run");
    // `cargo test --no-fail-fast 2>&1`: юнит-бинарник упал по сигналу, cargo
    // сказал об этом («Caused by»), затем doctest-прогон упал сам — его место
    // паники не пропадает из-за обрыва первого.
    repo.write(
        "nff.log",
        "running 1 test\ntest tests::overflow ... \
         \nthread 'tests::overflow' (1) has overflowed its stack\n\
         error: test failed, to rerun pass `--lib`\n\nCaused by:\n\
         \x20 process didn't exit successfully: `/tmp/x/deps/x-1af` (signal: 6, SIGABRT)\n\
         \x20  Doc-tests x\n\nrunning 1 test\ntest src/lib.rs - f (line 1) ... FAILED\n\
         \nfailures:\n\n---- src/lib.rs - f (line 1) stdout ----\n\
         thread 'main' (7) panicked at src/lib.rs:5:1:\nboom\n\n\
         failures:\n    src/lib.rs - f (line 1)\n\n\
         test result: FAILED. 0 passed; 1 failed; 0 ignored;\n",
    );
    let run = repo.tool(&["digest", "nff.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("failed src/lib.rs - f (line 1) at src/lib.rs:5:1")
            && run.stdout.contains("without a `test result:` summary"),
        "{}",
        run.output()
    );
}

#[test]
fn a_failures_list_outside_a_run_does_not_leak_into_the_next_run() {
    let repo = TempRepo::new("digest-list-before-run");
    // Список с отступом вне прогона (хвост чужого вывода) не называет упавших
    // следующего прогона.
    repo.write(
        "stale.log",
        "failures:\n\x20   - stale_entry\n\n\
         running 1 test\ntest tests::b ... boom\nFAILED\n\nfailures:\n\n\
         failures:\n\x20   tests::b\n\n\
         test result: FAILED. 0 passed; 1 failed; 0 ignored;\n",
    );
    let run = repo.tool(&["digest", "stale.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("failed tests::b") && !run.stdout.contains("stale_entry"),
        "{}",
        run.output()
    );
}

#[test]
fn an_indented_failures_line_printed_by_a_test_opens_no_list() {
    let repo = TempRepo::new("digest-indented-header");
    // Отступ — признак вывода теста: заголовок списка libtest стоит в колонке 0.
    repo.write(
        "indented.log",
        "running 1 test\ntest tests::b ... about\n\x20   failures:\n\x20   junk_name\nFAILED\n\n\
         failures:\n\nfailures:\n\x20   tests::b\n\n\
         test result: FAILED. 0 passed; 1 failed; 0 ignored;\n",
    );
    let run = repo.tool(&["digest", "indented.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("failed tests::b") && !run.stdout.contains("junk_name"),
        "{}",
        run.output()
    );
}

#[test]
fn a_child_cargo_that_crashes_inside_a_test_does_not_swallow_the_parents_summary() {
    let repo = TempRepo::new("digest-child-crash");
    // Тест запускает дочерний `cargo test` с унаследованным stdio, и тот падает
    // по сигналу: вложенный прогон так и не получает сводки. Родитель жив и
    // закрывает свой прогон сам.
    repo.write(
        "child.log",
        "running 1 test\ntest tests::runs_child ... \
         \nrunning 1 test\ntest inner::overflow ... \
         \nthread 'inner::overflow' (3) has overflowed its stack\n\
         error: test failed, to rerun pass `--lib`\n\nCaused by:\n\
         \x20 process didn't exit successfully: `/tmp/f/deps/f-1af` (signal: 6, SIGABRT)\n\
         ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored;\n",
    );
    let run = repo.tool(&["digest", "child.log"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST OK (no errors; 1 passed)"),
        "{}",
        run.output()
    );
}

#[test]
fn a_target_without_libtest_that_dies_is_named_next_to_another_root() {
    let repo = TempRepo::new("digest-custom-harness");
    // `cargo test --no-fail-fast`: юнит-тест упал обычным образом, а цель с
    // `harness = false` вышла с кодом 1, не напечатав ни строки libtest. Её
    // итог со словом «Caused by» — собственный корень, а не каскад первого.
    repo.write(
        "nff.log",
        "running 1 test\ntest tests::unit ... FAILED\n\nfailures:\n\n\
         ---- tests::unit stdout ----\n\
         thread 'tests::unit' (1) panicked at src/lib.rs:3:9:\nunit boom\n\n\
         failures:\n    tests::unit\n\n\
         test result: FAILED. 0 passed; 1 failed; 0 ignored;\n\n\
         error: test failed, to rerun pass `--lib`\n\
         \x20    Running tests/c_custom.rs (target/debug/deps/c_custom-abc)\n\
         error: test failed, to rerun pass `--test c_custom`\n\nCaused by:\n\
         \x20 process didn't exit successfully: `/tmp/f/deps/c_custom-abc` (exit status: 1)\n",
    );
    let run = repo.tool(&["digest", "nff.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("DIGEST FAILED: 1 error, 1 failed test")
            && run.stdout.contains("c_custom"),
        "{}",
        run.output()
    );
}

#[test]
fn a_dead_binary_saved_as_stdout_and_stderr_is_one_error_not_two() {
    let repo = TempRepo::new("digest-dead-split");
    // `cargo test > run.out 2> run.err`: stdout остановился на строке теста без
    // сводки, stderr назвал, как бинарник умер. Это один упавший бинарник.
    repo.write(
        "reports/run.out",
        "running 2 tests\ntest tests::passes ... ok\n",
    );
    repo.write(
        "reports/run.err",
        "error: test failed, to rerun pass `--lib`\n\nCaused by:\n\
         \x20 process didn't exit successfully: `/tmp/f/deps/f-1af` (signal: 6, SIGABRT)\n",
    );
    let run = repo.tool(&["digest", "reports"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 1 error"),
        "{}",
        run.output()
    );
}

#[test]
fn every_dead_binary_of_split_streams_is_counted_once() {
    let repo = TempRepo::new("digest-dead-split-many");
    // Два мёртвых бинарника: один успел открыть прогон libtest, другой (цель
    // `harness = false`) не напечатал ни строки в stdout. Итого — два корня,
    // а не три и не четыре.
    repo.write(
        "reports/run.out",
        "running 2 tests\ntest tests::passes ... ok\n",
    );
    repo.write(
        "reports/run.err",
        "error: test failed, to rerun pass `--lib`\n\nCaused by:\n\
         \x20 process didn't exit successfully: `/tmp/f/deps/f-1af` (signal: 6, SIGABRT)\n\
         error: test failed, to rerun pass `--test c_custom`\n\nCaused by:\n\
         \x20 process didn't exit successfully: `/tmp/f/deps/c_custom-abc` (exit status: 1)\n",
    );
    let run = repo.tool(&["digest", "reports"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 2 errors") && run.stdout.contains("c_custom"),
        "{}",
        run.output()
    );
}

#[test]
fn in_one_stream_a_dead_target_does_not_cancel_a_run_cargo_already_cut() {
    let repo = TempRepo::new("digest-cut-and-dead");
    // `cargo test --no-fail-fast 2>&1`: юнит-бинарник упал по сигналу (cargo
    // сказал об этом рядом с прогоном — прогон оборван на месте), затем цель
    // `harness = false` вышла с кодом 1. Это два мёртвых бинарника, и один
    // «как умер» не заменяет другого.
    repo.write(
        "all.log",
        "running 1 test\ntest tests::overflow ... \n\
         error: test failed, to rerun pass `--lib`\n\nCaused by:\n\
         \x20 process didn't exit successfully: `/tmp/f/deps/f-1af` (signal: 6, SIGABRT)\n\
         \x20    Running tests/c_custom.rs (target/debug/deps/c_custom-abc)\n\
         error: test failed, to rerun pass `--test c_custom`\n\nCaused by:\n\
         \x20 process didn't exit successfully: `/tmp/f/deps/c_custom-abc` (exit status: 1)\n",
    );
    let run = repo.tool(&["digest", "all.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 2 errors")
            && run.stdout.contains("without a `test result:` summary")
            && run.stdout.contains("c_custom"),
        "{}",
        run.output()
    );
}
