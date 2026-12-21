//! Команда `cargo dacc digest` на журнале с `--message-format=short`
//! (решение 71, работа w-digest-nextest): диагностика занимает одну строку
//! `файл:строка:столбец: error[E…]: текст`, и digest называет код, файл, строку
//! и текст каждой различной ошибки, а `error: could not compile` остаётся
//! производной. Форма снята с настоящего `cargo build --message-format=short`.
//! Защита libtest та же, что у обычного вывода: строка такой формы внутри
//! захваченного вывода теста — вывод теста, а не ошибка компиляции.

use crate::common;

use common::json::parse;
use common::TempRepo;

/// Живая форма: четыре ошибки и предупреждение, итог cargo в конце.
const SHORT_BUILD: &str = "\
   Compiling sp v0.1.0 (/tmp/sp)\n\
src/lib.rs:1:23: error[E0425]: cannot find value `alpha` in this scope: not found in this scope\n\
src/lib.rs:2:23: error[E0425]: cannot find value `beta` in this scope: not found in this scope\n\
src/lib.rs:2:30: error[E0425]: cannot find value `gamma` in this scope: not found in this scope\n\
src/lib.rs:4:24: error[E0308]: mismatched types: expected `u32`, found `&str`\n\
src/lib.rs:3:23: warning: unused variable: `x`: help: if this is intentional, prefix it with an underscore: `_x`\n\
warning: `sp` (lib) generated 1 warning\n\
error: could not compile `sp` (lib) due to 4 previous errors; 1 warning emitted\n";

#[test]
fn every_distinct_short_error_is_named_with_code_file_line_and_text() {
    let repo = TempRepo::new("digest-short-errors");
    repo.write("short.log", SHORT_BUILD);
    let run = repo.tool(&["digest", "short.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    for named in [
        "error[E0425] src/lib.rs:1 cannot find value `alpha` in this scope: not found in this scope",
        "error[E0425] src/lib.rs:2 cannot find value `beta` in this scope: not found in this scope",
        "error[E0425] src/lib.rs:2 cannot find value `gamma` in this scope: not found in this scope",
        "error[E0308] src/lib.rs:4 mismatched types: expected `u32`, found `&str`",
        "warning[-] src/lib.rs:3 unused variable: `x`",
    ] {
        assert!(run.stdout.contains(named), "{named}\n{}", run.output());
    }
    // Итог cargo — производная: корень не вытеснен и не продублирован.
    assert!(
        !run.stdout.contains("could not compile"),
        "{}",
        run.output()
    );
    assert!(
        !run.stdout.contains("generated 1 warning"),
        "{}",
        run.output()
    );
    assert_eq!(run.verdict(), "DIGEST FAILED: 4 errors", "{}", run.output());
}

#[test]
fn the_machine_form_carries_the_column_of_a_short_error() {
    let repo = TempRepo::new("digest-short-json");
    repo.write("short.log", SHORT_BUILD);
    let run = repo.tool(&["digest", "short.log", "--format", "json"]);
    let outcome = parse(run.verdict());
    let digest = outcome.get("data").get("digest");
    assert_eq!(digest.get("errors").number(), Some(4));
    let first = &digest.get("messages").get("errors").list()[0];
    assert_eq!(first.get("code").text(), "E0425");
    assert_eq!(first.get("file").text(), "src/lib.rs");
    assert_eq!(first.get("line").number(), Some(1));
    assert_eq!(first.get("column").number(), Some(23));
}

#[test]
fn a_repeated_short_error_folds_into_a_count_and_a_codeless_one_is_named() {
    let repo = TempRepo::new("digest-short-repeat");
    repo.write(
        "short.log",
        "src/a.rs:10:5: error[E0425]: cannot find value `x` in this scope\n\
         src/a.rs:10:5: error[E0425]: cannot find value `x` in this scope\n\
         src/a.rs:12:1: error: expected one of `;` or `}`, found `fn`\n\
         error: could not compile `p` (lib) due to 3 previous errors\n",
    );
    let run = repo.tool(&["digest", "short.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("error[E0425] cannot find value `x` in this scope (×2, at src/a.rs:10:5)"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout
            .contains("error[-] src/a.rs:12 expected one of `;` or `}`, found `fn`"),
        "{}",
        run.output()
    );
    assert_eq!(run.verdict(), "DIGEST FAILED: 3 errors", "{}", run.output());
}

#[test]
fn colour_and_a_ci_time_prefix_do_not_hide_a_short_error() {
    let repo = TempRepo::new("digest-short-colour");
    repo.write(
        "short.log",
        "2026-11-01T12:00:00.1234567Z \u{1b}[1msrc/a.rs:10:5: \u{1b}[91merror[E0425]\u{1b}[0m: cannot find value `x`\n",
    );
    let run = repo.tool(&["digest", "short.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("error[E0425] src/a.rs:10 cannot find value `x`"),
        "{}",
        run.output()
    );
}

#[test]
fn a_short_line_in_the_output_of_a_running_test_is_not_a_compile_error() {
    let repo = TempRepo::new("digest-short-nocapture");
    // `--nocapture`: тест печатает строку такой формы между «running» и
    // «test result:». Это вывод теста, как и заголовок error[…] обычной формы.
    repo.write(
        "nocapture.log",
        "   Compiling sp v0.1.0 (/tmp/sp)\n\
         running 1 test\n\
         src/a.rs:10:5: error[E0425]: printed by a passing test\n\
         src/a.rs:11:5: warning: unused variable: `y`\n\
         test tests::noisy ... ok\n\n\
         test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n",
    );
    let run = repo.tool(&["digest", "nocapture.log"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(!run.stdout.contains("E0425"), "{}", run.output());
    assert!(!run.stdout.contains("warning["), "{}", run.output());
    assert_eq!(
        run.verdict(),
        "DIGEST OK (no errors; 1 passed)",
        "{}",
        run.output()
    );
}

#[test]
fn a_short_line_in_the_captured_output_of_a_failed_test_is_not_a_compile_error() {
    let repo = TempRepo::new("digest-short-captured");
    // Выдержка без заголовка «running 1 test» (хвост журнала CI): защитой
    // служит только блок «---- имя stdout ----».
    repo.write(
        "failed.log",
        "test tests::noisy ... FAILED\n\nfailures:\n\n\
         ---- tests::noisy stdout ----\n\
         src/b.rs:7:3: error[E0308]: printed by a failing test\n\
         thread 'tests::noisy' (1) panicked at src/lib.rs:9:5:\nnoisy\n\n\
         failures:\n    tests::noisy\n\n\
         test result: FAILED. 0 passed; 1 failed; 0 ignored;\n",
    );
    let run = repo.tool(&["digest", "failed.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(!run.stdout.contains("E0308"), "{}", run.output());
    assert_eq!(
        run.verdict(),
        "DIGEST FAILED: 1 failed test",
        "{}",
        run.output()
    );
}

#[test]
fn text_that_only_resembles_a_short_line_is_not_an_error() {
    let repo = TempRepo::new("digest-short-lookalike");
    // Ни одна из строк не есть «файл:строка:столбец: error»: путь пуст, номера
    // не числа, перед номерами слова с «: », диагностика вне начала строки.
    repo.write(
        "lookalike.log",
        "   Compiling sp v0.1.0 (/tmp/sp)\n\
         :1:2: error: no file\n\
         a.rs:x:2: error: no line\n\
         a.rs:1:y: error: no column\n\
         assertion failed: src/a.rs:10:5: error: boom\n\
         note: see src/a.rs:10:5: error[E0425]: quoted\n\
         thread 'main' panicked at src/a.rs:10:5:\n\
         \x20   Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.44s\n",
    );
    let run = repo.tool(&["digest", "lookalike.log"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(!run.stdout.contains("error["), "{}", run.output());
}

#[test]
fn a_json_message_rendered_in_the_short_form_keeps_a_clean_head() {
    let repo = TempRepo::new("digest-short-json-rendered");
    // `--message-format=json-diagnostic-short`: rendered несёт короткую строку,
    // а заголовок digest не должен тащить в себя путь и номера второй раз.
    let line = r#"{"reason":"compiler-message","message":{"level":"error","code":{"code":"E0425"},"rendered":"src/a.rs:10:5: error[E0425]: cannot find value `x` in this scope\n","spans":[{"file_name":"src/a.rs","line_start":10,"column_start":5,"is_primary":true}]}}"#;
    repo.write("json.log", &format!("{line}\n"));
    let run = repo.tool(&["digest", "json.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("error[E0425] src/a.rs:10 cannot find value `x` in this scope\n"),
        "{}",
        run.output()
    );
}
