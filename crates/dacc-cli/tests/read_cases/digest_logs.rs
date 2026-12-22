//! Команда `cargo dacc digest` на живых формах журналов (решение 71, работа
//! w-digest-reader): аварийный бинарник, хвост журнала, чистая сборка, две
//! паники в одном тесте, несколько прогонов libtest в одном журнале. Каждая
//! форма снята с настоящих `cargo build` и `cargo test`, а не придумана.

use crate::common;

use common::TempRepo;

/// Живая форма: тестовый бинарник упал по SIGABRT (stack overflow), блока
/// `---- stdout ----` нет, корневой ошибки в журнале тоже нет.
const CRASH_LOG: &str = "\
   Compiling probe v0.1.0 (/tmp/probe)\n\
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.15s\n\
     Running unittests src/lib.rs (target/debug/deps/probe-1af3058396f291d2)\n\
\n\
running 2 tests\n\
test tests::passes ... ok\n\
\n\
thread 'tests::overflow_stack' (1786187) has overflowed its stack\n\
fatal runtime error: stack overflow, aborting\n\
error: test failed, to rerun pass `--lib`\n\
\n\
Caused by:\n\
  process didn't exit successfully: `/tmp/probe/target/debug/deps/probe-1af` (signal: 6, SIGABRT: process abort signal)\n";

#[test]
fn a_crashed_test_binary_is_not_read_as_clean() {
    let repo = TempRepo::new("digest-crash");
    repo.write("crash.log", CRASH_LOG);
    let run = repo.tool(&["digest", "crash.log"]);
    // Каскадная строка без корня в журнале — сама свидетельство провала.
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 1 error"),
        "{}",
        run.output()
    );
    // Корень — оборванный прогон; итог cargo за ним свёрнут, а не повторён.
    assert!(
        run.stdout.contains("without a `test result:` summary")
            && !run.stdout.contains("test failed, to rerun"),
        "{}",
        run.output()
    );
}

#[test]
fn a_cascade_line_alone_still_fails_the_verdict() {
    let repo = TempRepo::new("digest-cascade-alone");
    // Хвост журнала: корневые ошибки обрезаны, итог cargo остался.
    repo.write(
        "tail.log",
        "error: could not compile `probe` (lib) due to 2 previous errors\n",
    );
    let run = repo.tool(&["digest", "tail.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 1 error"),
        "{}",
        run.output()
    );
}

#[test]
fn a_clean_cargo_log_is_understood_not_refused() {
    let repo = TempRepo::new("digest-clean-cargo");
    repo.write(
        "build.log",
        "   Compiling probe v0.1.0 (/tmp/probe)\n\
         \x20   Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.44s\n",
    );
    let run = repo.tool(&["digest", "build.log"]);
    assert_eq!(run.code, 0, "{}", run.output());
    // Журнал сборки о тестах молчит: ни «passed 0», ни «0 passed» не говорится.
    assert_eq!(run.verdict(), "DIGEST OK (no errors)", "{}", run.output());
    assert!(!run.stdout.contains("passed 0"), "{}", run.output());
    assert!(
        run.stdout.contains("suppressed 2 of 2 lines in 1 file"),
        "{}",
        run.output()
    );
}

#[test]
fn the_first_panic_names_the_cause_not_the_join() {
    let repo = TempRepo::new("digest-two-panics");
    // Поток паникует первым, `join().unwrap()` — вторым: причина — первая.
    repo.write(
        "threads.log",
        "running 1 test\ntest tests::threads ... FAILED\n\
         \nfailures:\n\n---- tests::threads stdout ----\n\
         \nthread '<unnamed>' (1) panicked at src/lib.rs:13:41:\nroot cause in worker\n\
         note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\
         \nthread 'tests::threads' (2) panicked at src/lib.rs:14:18:\n\
         called `Result::unwrap()` on an `Err` value: Any { .. }\n\n\n\
         failures:\n    tests::threads\n\n\
         test result: FAILED. 0 passed; 1 failed; 0 ignored;\n",
    );
    let run = repo.tool(&["digest", "threads.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("failed tests::threads at src/lib.rs:13:41 — root cause in worker"),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("Result::unwrap"), "{}", run.output());
}

#[test]
fn a_doctest_after_a_failed_unit_run_keeps_its_panic_place() {
    let repo = TempRepo::new("digest-two-runs");
    // `cargo test --no-fail-fast`: юнит-прогон упал, затем упал doctest.
    // Блоки второго прогона не принимаются за список имён первого.
    repo.write(
        "all.log",
        "running 1 test\ntest tests::unit ... FAILED\n\
         \nfailures:\n\n---- tests::unit stdout ----\n\
         thread 'tests::unit' (1) panicked at src/lib.rs:3:9:\nunit boom\n\n\
         failures:\n    tests::unit\n\n\
         test result: FAILED. 0 passed; 1 failed; 0 ignored;\n\n\
         error: test failed, to rerun pass `--lib`\n\
         \x20  Doc-tests probe\n\nrunning 1 test\ntest src/lib.rs - add (line 1) ... FAILED\n\
         \nfailures:\n\n---- src/lib.rs - add (line 1) stdout ----\n\
         Test executable failed (exit status: 101).\n\nstderr:\n\n\
         thread 'main' (7) panicked at src/lib.rs:5:1:\nassertion `left == right` failed\n\n\
         failures:\n    src/lib.rs - add (line 1)\n\n\
         test result: FAILED. 0 passed; 1 failed; 0 ignored;\n\n\
         error: doctest failed, to rerun pass `--doc`\n\
         error: 2 targets failed:\n    `--lib`\n    `--doc`\n",
    );
    let run = repo.tool(&["digest", "all.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("failed src/lib.rs - add (line 1) at src/lib.rs:5:1"),
        "{}",
        run.output()
    );
    // Итоги cargo — производные: ни одной «ошибки», только два упавших теста.
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 2 failed tests"),
        "{}",
        run.output()
    );
}

#[test]
fn a_crash_in_one_file_of_a_directory_survives_the_fold() {
    let repo = TempRepo::new("digest-crash-dir");
    // Каталог прогона: чистая сборка и упавший по сигналу тест. Поднятая в
    // ошибку производная не гасится повторно при сложении журналов.
    repo.write(
        "reports/01-build.log",
        "   Compiling probe v0.1.0 (/tmp/probe)\n\
         \x20   Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.44s\n",
    );
    repo.write("reports/02-test.log", CRASH_LOG);
    let run = repo.tool(&["digest", "reports"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 1 error"),
        "{}",
        run.output()
    );
}

#[test]
fn a_failed_build_finished_message_is_not_read_as_clean() {
    let repo = TempRepo::new("digest-build-failed");
    // `cargo build --message-format=json > build.json` с паникой в build.rs:
    // ошибка cargo ушла в stderr, в stdout — только артефакт и build-finished.
    repo.write(
        "build.json",
        "{\"reason\":\"compiler-artifact\",\"target\":{\"name\":\"build-script-build\"}}\n\
         {\"reason\":\"build-finished\",\"success\":false}\n",
    );
    let run = repo.tool(&["digest", "build.json"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 1 error"),
        "{}",
        run.output()
    );
}

#[test]
fn a_cargo_line_deeper_than_the_reader_limit_is_not_read_as_clean() {
    let repo = TempRepo::new("digest-deep-line");
    // Ошибка из цепочки сотен разных макросов: JSON глубже 1024 уровней, а
    // build-finished вырезан (только stdout). Прежде: DIGEST OK, exit 0.
    let deep = format!(
        "{{\"reason\":\"compiler-message\",\"message\":{}1{}}}\n",
        "{\"a\":".repeat(1100),
        "}".repeat(1100)
    );
    repo.write("deep.json", &deep);
    let run = repo.tool(&["digest", "deep.json"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 1 error"),
        "{}",
        run.output()
    );
    assert!(
        run.output().contains("unreadable cargo JSON line"),
        "{}",
        run.output()
    );
    assert!(
        run.output().contains("deep.json:1 unreadable"),
        "{}",
        run.output()
    );
}

/// Журнал шага nextest, снятый с упавшей калитки: nextest пишет пересланную строку JSON cargo и
/// её перевод строки двумя записями, и «error» из stderr cargo легло между ними.
const TORN_LINKER_LOG: &str = "\
   Compiling probe v0.1.0 (/x/probe)\n\
{\"reason\": \"compiler-message\", \"package_id\": \"path+file:///x/probe#0.1.0\", \"message\": {\"level\": \"error\", \"rendered\": \"error: linking with `cc` failed: exit status: 1\\n  |\\n  = note: rust-lld: error: unable to find library -ldacc_no_such_lib\\n\", \"spans\": [], \"code\": null, \"children\": [], \"message\": \"linking with `cc` failed: exit status: 1\"}}error\n\
: could not compile `probe` (lib test) due to 1 previous error\n\
{\"reason\":\"build-finished\",\"success\":false}\n\
error: command `cargo test --no-run --message-format json --all-targets` exited with code 101\n";

#[test]
fn a_cargo_line_torn_by_stderr_still_names_its_message() {
    let repo = TempRepo::new("digest-torn-line");
    repo.write("torn.log", TORN_LINKER_LOG);
    let run = repo.tool(&["digest", "torn.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 1 error"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("linking with `cc` failed"),
        "{}",
        run.output()
    );
    assert!(
        !run.output().contains("unreadable cargo JSON line"),
        "{}",
        run.output()
    );
}

#[test]
fn an_unread_file_in_a_directory_is_never_folded_into_clean() {
    let repo = TempRepo::new("digest-unread-file");
    // Чистая сборка и журнал постороннего скрипта без единой структуры cargo.
    repo.write(
        "reports/01-clean.log",
        "   Compiling probe v0.1.0 (/tmp/probe)\n\
         \x20   Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.44s\n",
    );
    repo.write(
        "reports/02-notes.log",
        "deploy finished\nFATAL: connection refused by db-01\nexit status 3\n",
    );
    let run = repo.tool(&["digest", "reports"]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.stdout.contains("DIGEST NOT UNDERSTOOD") && run.stdout.contains("02-notes.log"),
        "{}",
        run.output()
    );
    // Когда провал уже назван, нечитанный файл называется, а вердикт — FAILED.
    repo.write("reports/03-crash.log", CRASH_LOG);
    let named = repo.tool(&["digest", "reports"]);
    assert_eq!(named.code, 1, "{}", named.output());
    assert!(
        named.stdout.contains("not understood:") && named.stdout.contains("02-notes.log"),
        "{}",
        named.output()
    );
}

#[test]
fn stdout_and_stderr_saved_apart_do_not_double_count_the_cascade() {
    let repo = TempRepo::new("digest-split-streams");
    let error = |n: u32| {
        format!(
            "{{\"reason\":\"compiler-message\",\"message\":{{\"level\":\"error\",\"code\":{{\"code\":\"E0308\"}},\"rendered\":\"error[E0308]: mismatched types\\n\",\"spans\":[{{\"file_name\":\"src/lib.rs\",\"line_start\":{n},\"column_start\":1,\"is_primary\":true}}]}}}}\n"
        )
    };
    repo.write("reports/build.json", &format!("{}{}", error(1), error(2)));
    repo.write(
        "reports/build.err",
        "error: could not compile `perr` (lib) due to 2 previous errors\n",
    );
    let run = repo.tool(&["digest", "reports"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 2 errors"),
        "{}",
        run.output()
    );
}

#[test]
fn a_should_panic_test_is_one_failure_not_two() {
    let repo = TempRepo::new("digest-should-panic");
    repo.write(
        "sp.log",
        "running 1 test\ntest tests::does_not_panic - should panic ... FAILED\n\
         \nfailures:\n\n---- tests::does_not_panic stdout ----\n\
         note: test did not panic as expected at src/lib.rs:3:32\n\n\
         failures:\n    tests::does_not_panic\n\n\
         test result: FAILED. 0 passed; 1 failed; 0 ignored;\n",
    );
    let run = repo.tool(&["digest", "sp.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 1 failed test"),
        "{}",
        run.output()
    );
}

#[test]
fn one_status_looking_line_does_not_make_arbitrary_text_a_cargo_log() {
    let repo = TempRepo::new("digest-status-lookalike");
    repo.write(
        "deploy.log",
        "Running `./deploy.sh staging`\nFATAL: connection refused by db-01\nexit status 3\n",
    );
    repo.write(
        "report.log",
        "Compiling report v2 for Q3\nFAILED: totals do not match\n",
    );
    for name in ["deploy.log", "report.log"] {
        let run = repo.tool(&["digest", name]);
        assert_eq!(run.code, 2, "{name}: {}", run.output());
    }
}

#[test]
fn a_log_of_blank_lines_is_empty_and_reads_as_clean() {
    let repo = TempRepo::new("digest-blank");
    // Решение: пустой журнал нечего отвергать (успешный `cargo build -q` не
    // печатает ничего); журнал из пустых строк — тот же пустой.
    repo.write("blank.log", "\n  \n\t\n");
    let run = repo.tool(&["digest", "blank.log"]);
    assert_eq!(run.code, 0, "{}", run.output());
}

#[test]
fn a_coloured_log_is_read_like_a_plain_one() {
    let repo = TempRepo::new("digest-ansi");
    // `CARGO_TERM_COLOR=always`: цвет cargo — escape-последовательности ANSI
    // вокруг тех же слов; они срезаются до разбора.
    repo.write(
        "color.log",
        "\x1b[1m\x1b[91merror[E0308]\x1b[0m\x1b[1m: mismatched types\x1b[0m\n\
         \x20 \x1b[1m\x1b[94m-->\x1b[0m src/lib.rs:1:23\n\
         \x1b[1m\x1b[91merror\x1b[0m\x1b[1m: could not compile `probe3` (lib) due to 1 previous error\x1b[0m\n",
    );
    let run = repo.tool(&["digest", "color.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("error[E0308] src/lib.rs:1 mismatched types")
            && run.verdict().starts_with("DIGEST FAILED: 1 error"),
        "{}",
        run.output()
    );
}

#[test]
fn a_coloured_step_after_a_green_plain_step_still_fails_the_verdict() {
    let repo = TempRepo::new("digest-ansi-job-log");
    // Журнал всего job-а: libtest бесцветен и зелёный, clippy с `-D warnings`
    // цветной и красный. Нераспознанный цвет не должен прятаться за понятым
    // соседом.
    repo.write(
        "job.log",
        "running 1 test\ntest tests::ok ... ok\n\n\
         test result: ok. 1 passed; 0 failed; 0 ignored;\n\
         \x1b[1m\x1b[91merror\x1b[0m\x1b[1m: unused variable: `x`\x1b[0m\n\
         \x20 \x1b[1m\x1b[94m-->\x1b[0m src/lib.rs:3:9\n",
    );
    let run = repo.tool(&["digest", "job.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
}

#[test]
fn a_failed_cargo_doc_is_one_error_not_two() {
    let repo = TempRepo::new("digest-could-not-document");
    repo.write(
        "doc.log",
        "error: unresolved link to `NoSuchItem`\n --> src/lib.rs:1:7\n\
         \x20 = note: `-D rustdoc::broken-intra-doc-links` implied by `-D warnings`\n\
         error: could not document `x`\n",
    );
    let run = repo.tool(&["digest", "doc.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 1 error"),
        "{}",
        run.output()
    );
}

#[test]
fn a_json_diagnostic_with_ansi_codes_reads_like_a_plain_one() {
    let repo = TempRepo::new("digest-json-ansi");
    // `--message-format=json-diagnostic-rendered-ansi`: rendered несёт цвет как
    // JSON-экранирование \u001b; заголовок остаётся словами, а не мусором.
    let line = r#"{"reason":"compiler-message","message":{"level":"error","code":{"code":"E0308"},"rendered":"\u001b[0m\u001b[1m\u001b[38;5;9merror[E0308]\u001b[0m\u001b[0m\u001b[1m: mismatched types\u001b[0m\n --> src/lib.rs:5:18\n","spans":[{"file_name":"src/lib.rs","line_start":5,"column_start":18,"is_primary":true}]}}"#;
    repo.write("ansi.json", &format!("{line}\n"));
    let run = repo.tool(&["digest", "ansi.json"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("error[E0308] src/lib.rs:5 mismatched types\n"),
        "{}",
        run.output()
    );
}

#[test]
fn a_progress_bar_repaint_does_not_hide_the_error_after_it() {
    let repo = TempRepo::new("digest-progress-bar");
    // `CARGO_TERM_PROGRESS_WHEN=always`: полоса перерисовывается через `\r`, и
    // первая ошибка склеивается с ней в одну физическую строку.
    repo.write(
        "progress.log",
        "   Building [=====>        ] 1/3: probe\r   Building [=========>    ] 2/3: probe\r\
         error[E0308]: mismatched types\n --> src/lib.rs:5:18\n",
    );
    let run = repo.tool(&["digest", "progress.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("error[E0308] src/lib.rs:5 mismatched types"),
        "{}",
        run.output()
    );
}

#[test]
fn a_green_run_with_nocapture_output_that_looks_like_cargo_json_is_clean() {
    let repo = TempRepo::new("digest-nocapture-json");
    // `cargo test -- --nocapture`: тест печатает в stdout строку с началом
    // `{"reason":`, которая не разбирается. Внутри прогона libtest это вывод
    // теста, а не сообщение cargo: прогон зелёный, и digest тоже.
    repo.write(
        "nocap.log",
        "running 2 tests\n\
         {\"reason\":\"oops\n\
         test a ... ok\n\
         test b ... ok\n\
         \n\
         test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n",
    );
    let run = repo.tool(&["digest", "nocap.log"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("DIGEST OK"), "{}", run.output());
    assert!(!run.output().contains("unreadable"), "{}", run.output());
}

#[test]
fn an_unreadable_cargo_line_names_its_file_in_directory_mode() {
    let repo = TempRepo::new("digest-unreadable-dir");
    // Одна и та же строка N в двух файлах каталога: места разные, имя файла в
    // месте есть, и две строки не сливаются в одно место.
    let cut = "{\"reason\":\"compiler-message\",\"message\":{\"level\":\n";
    repo.write("reports/a.json", &format!("note\n{cut}"));
    repo.write("reports/b.json", &format!("note\n{cut}"));
    let run = repo.tool(&["digest", "reports"]);
    assert_eq!(run.code, 1, "{}", run.output());
    let out = run.output();
    assert!(out.contains("a.json:2:1"), "{out}");
    assert!(out.contains("b.json:2:1"), "{out}");
    assert!(!out.contains("<log>"), "{out}");
}
