//! Команда `cargo dacc digest` на отказе nextest составить список тестов
//! (решение 74, работа w-gate-nextest). Цель с `harness = false` и своим `main`
//! роняет весь прогон на опросе `--list --format terse`: заголовок `error:
//! creating test list failed` один на все бинарники, а виновного называет
//! строка под `Caused by:`. Формы сняты с настоящего `cargo nextest run` 0.9.137
//! на пробном крейте с двумя целями `harness = false`; путь пробного крейта
//! заменён.

use crate::common;

use common::TempRepo;

fn digest(name: &str, log: &str) -> common::Run {
    let repo = TempRepo::new(name);
    repo.write("run.log", log);
    repo.tool(&["digest", "run.log"])
}

/// Цель печатает строку, не оканчивающуюся на `: test`.
const PRINTED: &str = r#"{"reason":"build-finished","success":true}
   Compiling p3 v0.1.0 (/work/p3)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
error: creating test list failed

Caused by:
  for `p3::hgreen`, line "hgreen ran" did not end with the string ": test" or ": benchmark"
  full output:
  hgreen ran

"#;

/// Цель выходит с кодом 3 уже на опросе.
const EXITED: &str = r#"{"reason":"build-finished","success":true}
   Compiling p3 v0.1.0 (/work/p3)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.34s
error: creating test list failed

Caused by:
  for `p3::hred`, command `/work/p3/target/debug/deps/hred-3c39d3cd4eb4a7a2 --list --format terse` exited with exit code 3
  --- stdout:

  --- stderr:
  hred broke

  ---
"#;

#[test]
fn a_print_that_is_not_the_libtest_protocol_names_the_binary_that_broke_the_list() {
    let run = digest("digest-list-printed", PRINTED);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("for `p3::hgreen`, line \"hgreen ran\" did not end with the string"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("creating test list failed"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().starts_with("DIGEST FAILED"),
        "{}",
        run.output()
    );
}

#[test]
fn an_exit_code_at_the_list_names_the_binary_the_code_and_the_first_stderr_line() {
    let run = digest("digest-list-exited", EXITED);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains(
            "for `p3::hred`, command `hred-3c39d3cd4eb4a7a2 --list --format terse` exited with exit code 3 (stderr: hred broke)"
        ),
        "{}",
        run.output()
    );
    // Путь пробного крейта в ответ не попадает: он вытеснил бы код выхода.
    assert!(!run.stdout.contains("/work/p3/target"), "{}", run.output());
}

#[test]
fn the_cause_survives_color_and_a_merged_stream() {
    // CARGO_TERM_COLOR=always красит заголовок; поток cargo и nextest в одном
    // файле, как пишет его калитка.
    let colored = PRINTED.replace("error: creating", "\u{1b}[31;1merror\u{1b}[0m: creating");
    assert_ne!(colored, PRINTED);
    let run = digest("digest-list-colored", &colored);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("for `p3::hgreen`"), "{}", run.output());
}

#[test]
fn a_list_header_without_a_cause_stays_a_plain_error() {
    // Заголовок без «Caused by:» расширять нечем: он остаётся как есть.
    let run = digest(
        "digest-list-bare",
        "error: creating test list failed\n\nsomething else\n",
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("creating test list failed")
            && !run.stdout.contains("creating test list failed:"),
        "{}",
        run.output()
    );
}
