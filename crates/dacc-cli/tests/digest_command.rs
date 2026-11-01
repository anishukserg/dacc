//! Команда `cargo dacc digest` (решение 71, работа w-digest-reader): ридер
//! существующих журналов — ничего не запускает, ничего не пишет. Различное —
//! по строке, повторы — счётчиком, упавшие тесты — именами с местом паники;
//! source и число свёрнутых строк названы всегда. Коды выхода: 0 — чисто,
//! 1 — журнал называет ошибки или упавшие, 2 — дурное использование.

mod common;

use common::json::{parse, Json};
use common::TempRepo;

/// Строка-сообщение cargo с ошибкой: код, спан, rendered — как живой вывод.
const ERROR_LINE: &str = r#"{"reason":"compiler-message","package_id":"p","message":{"level":"error","code":{"code":"E0308"},"rendered":"error[E0308]: mismatched types\n --> src/lib.rs:5:18\n","spans":[{"file_name":"src/lib.rs","line_start":5,"column_start":18,"is_primary":true}]}}"#;

/// Строка-сообщение с предупреждением.
const WARNING_LINE: &str = r#"{"reason":"compiler-message","message":{"level":"warning","code":{"code":"unused_variables"},"rendered":"warning: unused variable: `x`\n","spans":[{"file_name":"src/a.rs","line_start":3,"column_start":9,"is_primary":true}]}}"#;

/// Артефакт сборки: сворачивается, в digest не попадает.
const ARTIFACT_LINE: &str =
    r#"{"reason":"compiler-artifact","target":{"name":"a"},"filenames":[]}"#;

/// Живой смешанный вывод прогона тестов: JSON вперемешку с libtest.
const TEST_LOG: &str = "\
{artifact}\n\
\nrunning 2 tests\ntest tests::passes ... ok\ntest tests::boom ... FAILED\n\
\nfailures:\n\n---- tests::boom stdout ----\n\
thread 'tests::boom' (115) panicked at src/lib.rs:9:5:\n\
assertion `left == right` failed: deliberate mismatch\n\
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\
\nfailures:\n    tests::boom\n\n\
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";

/// Текстовый журнал без JSON: заголовок и спан строками, как лог калитки.
const TEXT_LOG: &str = "\
error[E0308]: mismatched types\n\
 --> src/lib.rs:5:18\n\
  |\n\
5 |     let x: u32 = \"not a number\";\n\
  |            --  ^^^^^^^^^^^^^^^ expected `u32`, found `&str`\n\
\n\
error: aborting due to 1 previous error\n\
\n\
For more information about this error, try `rustc --explain E0308`.\n";

#[test]
fn a_clean_log_passes_with_the_passed_count() {
    let repo = TempRepo::new("digest-clean");
    repo.write(
        "run.log",
        &format!(
            "{{\"reason\":\"build-finished\",\"success\":true}}\n{ARTIFACT_LINE}\ntest a ... ok\ntest b ... ok\n"
        ),
    );
    let run = repo.tool(&["digest", "run.log"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST OK (no errors; 2 passed)"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("source: run.log"), "{}", run.output());
}

#[test]
fn an_error_log_names_the_error_once_with_its_span() {
    let repo = TempRepo::new("digest-error");
    // Две строки одного сообщения и одна другого: свёртка в две записи.
    repo.write(
        "run.log",
        &format!("{ERROR_LINE}\n{ERROR_LINE}\n{WARNING_LINE}\n"),
    );
    let run = repo.tool(&["digest", "run.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("error[E0308] src/lib.rs:5 mismatched types ×2"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout
            .contains("warning[unused_variables] src/a.rs:3 unused variable: `x`"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 2 errors"),
        "{}",
        run.output()
    );
}

#[test]
fn a_failing_test_log_names_the_test_and_the_panic_place() {
    let repo = TempRepo::new("digest-failed-test");
    repo.write("test.log", TEST_LOG);
    let run = repo.tool(&["digest", "test.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains(
            "failed tests::boom at src/lib.rs:9:5 — assertion `left == right` failed: deliberate mismatch"
        ),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 1 failed test"),
        "{}",
        run.output()
    );
    // Счёт — из сводки, не построчный.
    assert!(
        run.stdout.contains("passed 1, ignored 0, suppressed"),
        "{}",
        run.output()
    );
}

#[test]
fn a_text_log_without_json_is_read_by_its_lines() {
    let repo = TempRepo::new("digest-text");
    repo.write("gate.log", TEXT_LOG);
    let run = repo.tool(&["digest", "gate.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("error[E0308] src/lib.rs:5 mismatched types"),
        "{}",
        run.output()
    );
    // «error: aborting…» — производная строка каскада, не отдельная ошибка.
    assert!(
        !run.stdout.contains("error[-] aborting due to"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 1 error"),
        "{}",
        run.output()
    );
}

#[test]
fn a_directory_is_read_recursively_and_folded() {
    let repo = TempRepo::new("digest-dir");
    repo.write("reports/01-check.log", ERROR_LINE);
    repo.write("reports/02-test.log", TEST_LOG);
    let run = repo.tool(&["digest", "reports"]);
    assert_eq!(run.code, 1, "{}", run.output());
    // Журнал ошибок в одном файле и тесты в другом: один digest.
    assert!(
        run.stdout
            .contains("error[E0308] src/lib.rs:5 mismatched types"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("failed tests::boom"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("in 2 files"), "{}", run.output());
}

#[test]
fn json_carries_the_digest_object_and_the_outcome() {
    let repo = TempRepo::new("digest-json");
    repo.write("run.log", &format!("{ERROR_LINE}\n{WARNING_LINE}\n"));
    let run = repo.tool(&["digest", "run.log", "--format", "json"]);
    assert_eq!(run.code, 1, "{}", run.output());
    let last = run.stdout.lines().last().unwrap_or_default();
    let outcome = parse(last);
    assert_eq!(outcome.get("schema").text(), "dacc-outcome");
    assert_eq!(outcome.get("command").text(), "digest");
    assert!(!outcome.get("ok").flag());
    assert_eq!(outcome.get("code").text(), "digest-failed");
    let digest = outcome.get("data").get("digest");
    assert_eq!(digest.get("schema").text(), "dacc-digest");
    assert_eq!(digest.get("files").number(), Some(1));
    assert_eq!(digest.get("source").text(), "run.log");
    assert_eq!(digest.get("errors").number(), Some(1));
    let error = &digest.get("messages").get("errors").list()[0];
    assert_eq!(error.get("code").text(), "E0308");
    assert_eq!(error.get("file").text(), "src/lib.rs");
    assert_eq!(error.get("line").number(), Some(5));
    assert_eq!(error.get("head").text(), "mismatched types");
}

#[test]
fn a_missing_path_and_bad_flags_are_refused_with_a_code() {
    let repo = TempRepo::new("digest-refusals");
    let missing = repo.tool(&["digest", "no-such.log"]);
    assert_eq!(missing.code, 2, "{}", missing.output());
    let no_path = repo.tool(&["digest"]);
    assert_eq!(no_path.code, 2, "{}", no_path.output());
    let bad_flag = repo.tool(&["digest", "run.log", "--status", "Active"]);
    assert_eq!(bad_flag.code, 2, "{}", bad_flag.output());
}

#[test]
fn the_reader_writes_and_runs_nothing_and_needs_no_repository() {
    let repo = TempRepo::new("digest-readonly");
    repo.write("run.log", &format!("{ERROR_LINE}\n"));
    let before = repo.git(&["status", "--porcelain"]);
    let run = repo.tool(&["digest", "run.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    let after = repo.git(&["status", "--porcelain"]);
    assert_eq!(before, after, "digest changed the tree");
    // Вне git-репозитория: команда читает журнал и отвечает тем же вердиктом.
    let file = repo.outside("bare.log", "test a ... ok\ntest b ... ok\n");
    let dir = file.parent().expect("у файла есть каталог").to_owned();
    let plain = repo.tool_in(&dir, &["digest", "bare.log"]);
    assert_eq!(plain.code, 0, "{}", plain.output());
    assert!(
        plain
            .verdict()
            .starts_with("DIGEST OK (no errors; 2 passed)"),
        "{}",
        plain.output()
    );
}

#[test]
fn a_ci_log_with_time_prefixes_names_its_errors() {
    let repo = TempRepo::new("digest-ci-prefix");
    repo.write(
        "ci.log",
        "2026-10-31T12:34:56.1234567Z error[E0308]: mismatched types\n\
         2026-10-31T12:34:56.1234568Z  --> src/lib.rs:5:18\n\
         2026-10-31T12:34:56.1234569Z error: could not compile `dacc` (bin) due to 1 previous error\n",
    );
    let run = repo.tool(&["digest", "ci.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("error[E0308] src/lib.rs:5 mismatched types"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 1 error"),
        "{}",
        run.output()
    );
}

#[test]
fn an_unrecognized_log_is_refused_not_read_as_clean() {
    let repo = TempRepo::new("digest-not-understood");
    // rustc --error-format=json: диагностики без cargo-обёртки reason.
    repo.write(
        "rustc.json",
        "{\"$message_type\":\"diagnostic\",\"message\":\"mismatched types\",\"level\":\"error\"}\n",
    );
    let run = repo.tool(&["digest", "rustc.json"]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.stdout.contains("DIGEST NOT UNDERSTOOD"),
        "{}",
        run.output()
    );

    let json = repo.tool(&["digest", "rustc.json", "--format", "json"]);
    assert_eq!(json.code, 2, "{}", json.output());
    let last = json.stdout.lines().last().unwrap_or_default();
    let outcome = parse(last);
    assert_eq!(outcome.get("schema").text(), "dacc-outcome");
    assert_eq!(outcome.get("code").text(), "digest-not-understood");
    assert!(!outcome.get("ok").flag());
}

#[test]
fn a_cascade_error_is_not_counted_as_an_error() {
    let repo = TempRepo::new("digest-cascade");
    // Две корневые ошибки и одна каскадная строка: счёт — 2, не 3.
    repo.write(
        "run.log",
        "error[E0308]: mismatched types\n --> src/lib.rs:2:1\n\
         error[E0277]: cannot add `&str` to `usize`\n --> src/lib.rs:8:1\n\
         error: could not compile `dacc` (bin) due to 2 previous errors\n",
    );
    let run = repo.tool(&["digest", "run.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("DIGEST FAILED: 2 errors"),
        "{}",
        run.output()
    );
    assert!(
        !run.stdout.contains("could not compile"),
        "{}",
        run.output()
    );
}

#[test]
fn a_cascade_compiler_message_is_not_an_error_in_json() {
    let repo = TempRepo::new("digest-cascade-json");
    let cascade = r#"{"reason":"compiler-message","message":{"level":"error","rendered":"error: could not compile `dacc` (bin) due to 1 previous error"}}"#;
    repo.write("run.log", &format!("{ERROR_LINE}\n{cascade}\n"));
    let run = repo.tool(&["digest", "run.log", "--format", "json"]);
    assert_eq!(run.code, 1, "{}", run.output());
    let last = run.stdout.lines().last().unwrap_or_default();
    let outcome = parse(last);
    let digest = outcome.get("data").get("digest");
    assert_eq!(digest.get("errors").number(), Some(1));
    let errors = digest.get("messages").get("errors").list();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].get("code").text(), "E0308");
}

#[test]
fn a_doctest_log_keeps_the_panic_place_after_the_harness_preamble() {
    let repo = TempRepo::new("digest-doctest");
    repo.write(
        "doc.log",
        "running 1 test\ntest src/lib.rs - add (line 3) ... FAILED\n\
         \nfailures:\n\n---- src/lib.rs - add (line 3) stdout ----\n\
         Test executable failed (exit status: 101).\n\
         \nthread 'main' panicked at src/lib.rs:5:1:\n\
         assertion `left == right` failed\n  left: 4\n right: 5\n\
         note: run with `RUST_BACKTRACE=1`\n\nfailures:\n    src/lib.rs - add (line 3)\n\n\
         test result: FAILED. 0 passed; 1 failed; 0 ignored;\n",
    );
    let run = repo.tool(&["digest", "doc.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("failed src/lib.rs - add (line 3) at src/lib.rs:5:1"),
        "{}",
        run.output()
    );
}

#[test]
fn a_message_without_rendered_reads_its_message_field() {
    let repo = TempRepo::new("digest-no-rendered");
    let line = r#"{"reason":"compiler-message","message":{"level":"error","code":{"code":"E0308"},"message":"mismatched types","spans":[{"file_name":"src/lib.rs","line_start":5,"column_start":18,"is_primary":true}]}}"#;
    repo.write("run.log", &format!("{line}\n"));
    let run = repo.tool(&["digest", "run.log"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("error[E0308] src/lib.rs:5 mismatched types"),
        "{}",
        run.output()
    );
}

/// Инвариант RFC-0004 «digest всегда называет путь к полному журналу и точное
/// число подавленных сообщений» исполняется (работа w-digest-invariant): формы
/// журналов с заранее построенными числами — чистый, с ошибкой, текстовый с
/// каскадом, каталог, JSON. Новая ветка вердикта, которая напечатала бы digest
/// без строки `source:` или с округлённым числом, краснит этот тест.
#[dacc_derive::doc_anchor(id = "digest-source-and-suppressed-enforced")]
#[test]
fn every_digest_names_its_source_and_the_exact_suppressed_count() {
    let repo = TempRepo::new("digest-invariant");
    // Три строки-артефакта: все свёрнуты.
    let artifacts = format!("{ARTIFACT_LINE}\n{ARTIFACT_LINE}\n{ARTIFACT_LINE}\n");
    // Ошибка (не свёрнута) и две строки-артефакта: свёрнуты две из трёх.
    let one_error = format!("{ERROR_LINE}\n{ARTIFACT_LINE}\n{ARTIFACT_LINE}\n");
    // Текстовый журнал: заголовок со спаном — одна ошибка; итог cargo — её
    // производная, строка «For more information…» не распознана: свёрнуты две
    // из четырёх.
    let text = "error[E0308]: mismatched types\n --> src/lib.rs:5:18\n\
                error: aborting due to 1 previous error\n\
                For more information about this error, try `rustc --explain E0308`.\n";
    repo.write("clean.log", &artifacts);
    repo.write("error.log", &one_error);
    repo.write("text.log", text);
    repo.write("reports/01.log", &artifacts);
    repo.write("reports/02.log", &one_error);
    let cases = [
        ("clean.log", 0, "suppressed 3 of 3 lines in 1 file"),
        ("error.log", 1, "suppressed 2 of 3 lines in 1 file"),
        ("text.log", 1, "suppressed 2 of 4 lines in 1 file"),
        ("reports", 1, "suppressed 5 of 6 lines in 2 files"),
    ];
    for (path, code, summary) in cases {
        let run = repo.tool(&["digest", path]);
        assert_eq!(run.code, code, "{path}: {}", run.output());
        assert!(
            run.stdout.contains(summary),
            "{path}: нет «{summary}»\n{}",
            run.output()
        );
        assert!(
            run.stdout.contains(&format!("source: {path}")),
            "{path}: нет строки source:\n{}",
            run.output()
        );
    }
    // Машинная форма несёт те же поля: источник, число строк и подавленное.
    let run = repo.tool(&["digest", "error.log", "--format", "json"]);
    let digest = parse(run.stdout.lines().last().unwrap_or_default());
    let digest = digest.get("data").get("digest");
    assert_eq!(digest.get("source").text(), "error.log");
    assert_eq!(digest.get("lines").number(), Some(3));
    assert_eq!(digest.get("suppressed").number(), Some(2));
}

/// Json-помощник: флаг и число.
impl Json {
    fn flag(&self) -> bool {
        matches!(self, Json::Bool(true))
    }

    fn number(&self) -> Option<usize> {
        match self {
            Json::Number(text) => text.parse().ok(),
            _ => None,
        }
    }
}
