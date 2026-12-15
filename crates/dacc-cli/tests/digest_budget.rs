//! Потолок ответа digest и свёртка повторов (RFC-0004, решение 73, работа
//! w-access-budgets): сообщения с одинаковыми кодом и текстом — одна строка с
//! числом и первым местом; ответ не больше 8192 байт в тексте и в JSON; при
//! усечении ошибки идут раньше упавших тестов, упавшие раньше предупреждений,
//! а числа всех ошибок и упавших названы. Журналы синтетические.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(
    clippy::format_push_string,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::needless_raw_string_hashes,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;

use common::json::{parse, Json};
use common::{Run, TempRepo};

const LIMIT: usize = 8192;

/// Строка короткого формата `--message-format=short`.
fn short(level: &str, code: Option<&str>, head: &str, file: &str, line: usize) -> String {
    let code = code.map_or_else(String::new, |code| format!("[{code}]"));
    format!("{file}:{line}:5: {level}{code}: {head}\n")
}

/// Сообщение компилятора строкой JSON cargo.
fn message(level: &str, code: Option<&str>, head: &str, file: &str, line: usize) -> String {
    let (name, shown) = match code {
        Some(code) => (format!("{{\"code\":\"{code}\"}}"), format!("[{code}]")),
        None => ("null".to_owned(), String::new()),
    };
    format!(
        "{{\"reason\":\"compiler-message\",\"message\":{{\"level\":\"{level}\",\"code\":{name},\"rendered\":\"{level}{shown}: {head}\\n --> {file}:{line}:5\\n\",\"spans\":[{{\"file_name\":\"{file}\",\"line_start\":{line},\"column_start\":5,\"is_primary\":true}}]}}}}\n"
    )
}

/// Журнал: ошибки (каждая `repeats` раз, в разных местах), предупреждения, затем
/// прогон libtest с тремя упавшими.
fn mixed_log(errors: usize, warnings: usize, failed: bool, repeats: usize) -> String {
    let mut log = String::new();
    for repeat in 0..repeats {
        for i in 0..errors {
            let head =
                format!("cannot find value `v{i:04}` in this scope: not found in this scope");
            log.push_str(&short(
                "error",
                Some("E0425"),
                &head,
                "src/e.rs",
                repeat * 1000 + i + 1,
            ));
        }
    }
    for i in 0..warnings {
        let head = format!("unused variable: `u{i:04}`: help: if this is intentional, prefix it");
        log.push_str(&short("warning", None, &head, "src/w.rs", i + 1));
    }
    if failed {
        log.push_str("running 4 tests\ntest t::a ... FAILED\ntest t::b ... FAILED\ntest t::c ... FAILED\ntest t::ok ... ok\n\nfailures:\n");
        for name in ["a", "b", "c"] {
            log.push_str(&format!(
                "\n---- t::{name} stdout ----\nthread 't::{name}' (1) panicked at src/t.rs:1:1:\nboom {name}\n"
            ));
        }
        log.push_str("\nfailures:\n    t::a\n    t::b\n    t::c\n\ntest result: FAILED. 1 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out;\n");
    }
    log
}

fn digest(repo: &TempRepo, log: &str, extra: &[&str]) -> Run {
    repo.write("run.log", log);
    let mut args = vec!["digest", "run.log"];
    args.extend_from_slice(extra);
    repo.tool(&args)
}

/// Исход `--format json`: один объект, данные digest лежат в `data.digest`.
fn answer_of(run: &Run) -> Json {
    parse(&run.stdout)
}

fn sound(run: &Run, code: i32) {
    assert_eq!(run.code, code, "{}", run.output());
    assert!(
        run.stdout.len() <= LIMIT,
        "ответ длиной {} байт",
        run.stdout.len()
    );
    assert!(!run.stdout.contains('\u{fffd}'), "символ разрезан");
}

fn lines_with<'a>(run: &'a Run, start: &str) -> Vec<&'a str> {
    run.stdout
        .lines()
        .filter(|line| line.starts_with(start))
        .collect()
}

#[test]
fn repeats_of_a_message_fold_into_one_line_whatever_their_place() {
    let repo = TempRepo::new("budget-fold-short");
    let mut log = String::new();
    let head = "failed to resolve: use of undeclared type `Foo`";
    for i in 0..300 {
        let file = if i % 2 == 0 { "src/a.rs" } else { "src/b.rs" };
        log.push_str(&short("error", Some("E0433"), head, file, 10 + i));
    }
    log.push_str(&short(
        "error",
        Some("E0308"),
        "mismatched types",
        "src/c.rs",
        1,
    ));
    log.push_str(&short("error", Some("E0432"), head, "src/d.rs", 2));
    let run = digest(&repo, &log, &[]);
    sound(&run, 1);
    // Одна строка с числом и первым местом; тот же текст с другим кодом — отдельно.
    assert_eq!(
        lines_with(&run, "error[E0433]"),
        ["error[E0433] failed to resolve: use of undeclared type `Foo` (×300, at src/a.rs:10:5, src/b.rs:11:5, src/a.rs:12:5, +297 more)"]
    );
    assert_eq!(
        lines_with(&run, "error[E0432]").len(),
        1,
        "{}",
        run.output()
    );
    // Единичное сообщение — прежней строкой.
    assert!(run
        .stdout
        .contains("error[E0308] src/c.rs:1 mismatched types\n"));
    assert_eq!(run.verdict(), "DIGEST FAILED: 302 errors");

    let json = repo.tool(&["digest", "run.log", "--format", "json"]);
    sound(&json, 1);
    let outcome = answer_of(&json);
    let digest = outcome.get("data").get("digest");
    assert_eq!(digest.get("errors").number(), Some(302));
    let errors = digest.get("messages").get("errors").list();
    assert_eq!(errors.len(), 3);
    let first = &errors[0];
    assert_eq!(
        first.keys(),
        ["code", "file", "line", "column", "head", "count"]
    );
    assert_eq!(first.get("count").number(), Some(300));
    assert_eq!(first.get("file").text(), "src/a.rs");
    assert_eq!(first.get("line").number(), Some(10));
    assert_eq!(first.get("column").number(), Some(5));
}

#[test]
fn repeats_fold_in_the_cargo_json_too_and_warnings_with_them() {
    let repo = TempRepo::new("budget-fold-json");
    let mut log = String::new();
    for i in 0..200 {
        let file = format!("src/m{}.rs", i % 7);
        log.push_str(&message(
            "error",
            Some("E0432"),
            "unresolved import `crate::x`",
            &file,
            i + 1,
        ));
        log.push_str(&message(
            "warning",
            None,
            "unused variable: `x`",
            &file,
            i + 1,
        ));
    }
    log.push_str(&message(
        "error",
        Some("E0432"),
        "unresolved import `crate::y`",
        "src/y.rs",
        3,
    ));
    let run = digest(&repo, &log, &[]);
    sound(&run, 1);
    assert_eq!(
        lines_with(&run, "error[E0432]"),
        [
            "error[E0432] unresolved import `crate::x` (×200, at src/m0.rs:1:5, src/m1.rs:2:5, src/m2.rs:3:5, +197 more)",
            "error[E0432] src/y.rs:3 unresolved import `crate::y`"
        ]
    );
    assert_eq!(
        lines_with(&run, "warning[-]"),
        ["warning[-] unused variable: `x` (×200, at src/m0.rs:1:5, src/m1.rs:2:5, src/m2.rs:3:5, +197 more)"]
    );
    let json = repo.tool(&["digest", "run.log", "--format", "json"]);
    let outcome = answer_of(&json);
    let digest = outcome.get("data").get("digest");
    assert_eq!(digest.get("warnings").number(), Some(200));
    assert_eq!(digest.get("messages").get("warnings").list().len(), 1);
    assert_eq!(
        digest.keys(),
        [
            "schema",
            "ok",
            "files",
            "source",
            "lines",
            "errors",
            "warnings",
            "messages",
            "failed_tests",
            "failed",
            "passed",
            "ignored",
            "suppressed",
            "unread",
            "shown",
            "total",
            "truncated"
        ]
    );
}

#[test]
fn errors_keep_their_place_before_failed_tests_and_failed_before_warnings() {
    let repo = TempRepo::new("budget-order");
    // Ошибки и упавшие влезают, предупреждения вытеснены частично.
    let run = digest(&repo, &mixed_log(60, 150, true, 1), &[]);
    sound(&run, 1);
    let lines: Vec<&str> = run.stdout.lines().collect();
    let last_error = lines.iter().rposition(|l| l.starts_with("error[")).unwrap();
    let first_failed = lines.iter().position(|l| l.starts_with("failed ")).unwrap();
    let first_warning = lines
        .iter()
        .position(|l| l.starts_with("warning["))
        .unwrap();
    assert!(last_error < first_failed && first_failed < first_warning);
    assert_eq!(lines_with(&run, "error[").len(), 60);
    assert_eq!(lines_with(&run, "failed ").len(), 3);
    let warnings = lines_with(&run, "warning[").len();
    assert!(warnings > 0 && warnings < 150, "{warnings}");
    // Подвал последний перед вердиктом, числа всех названы, `suppressed` и
    // `source:` на месте.
    assert_eq!(run.verdict(), "DIGEST FAILED: 60 errors, 3 failed tests");
    let footer = lines[lines.len() - 2];
    assert!(
        footer.starts_with(&format!("shown {} of {} entries", 60 + 3 + warnings, 213)),
        "{footer}"
    );
    assert!(
        footer.contains("(60 errors, 3 failed tests, 150 warnings in all)"),
        "{footer}"
    );
    assert!(
        footer.ends_with("cargo dacc digest run.log --full"),
        "{footer}"
    );
    assert!(lines.iter().any(|l| l.contains("suppressed ")));
    assert!(lines.contains(&"source: run.log"));
}

#[test]
fn a_cut_never_hides_the_number_of_errors_and_failed_tests() {
    let repo = TempRepo::new("budget-counts");
    // Одни ошибки не влезают: списка упавших нет, а их число названо.
    let run = digest(&repo, &mixed_log(120, 150, true, 2), &[]);
    sound(&run, 1);
    // Каждая из 120 различных ошибок встретилась дважды: число ошибок — 240, а не
    // число показанных или различных.
    assert_eq!(run.verdict(), "DIGEST FAILED: 240 errors, 3 failed tests");
    assert!(lines_with(&run, "warning[").is_empty());
    assert!(lines_with(&run, "failed ").is_empty());
    // Корневая причина — первая по появлению — на месте, хвост списка отброшен.
    assert!(run.stdout.contains("`v0000`") && !run.stdout.contains("`v0119`"));
    let footer = run.stdout.lines().rev().nth(1).unwrap();
    assert!(
        footer.contains("(240 errors, 3 failed tests, 150 warnings in all)"),
        "{footer}"
    );
    assert!(run.stdout.contains("source: run.log") && run.stdout.contains("suppressed "));

    let answer = digest(&repo, &mixed_log(120, 150, true, 2), &["--format", "json"]);
    sound(&answer, 1);
    let outcome = answer_of(&answer);
    let json = outcome.get("data").get("digest");
    assert_eq!(json.get("errors").number(), Some(240));
    assert_eq!(json.get("failed_tests").number(), Some(3));
    assert_eq!(json.get("warnings").number(), Some(150));
    let (shown, total) = (
        json.get("shown").number().unwrap(),
        json.get("total").number().unwrap(),
    );
    assert_eq!(total, 120 + 3 + 150);
    let listed = json.get("messages").get("errors").list().len()
        + json.get("messages").get("warnings").list().len()
        + json.get("failed").list().len();
    assert_eq!(listed, shown);
    assert!(json.get("truncated").flag() && shown < total);
    assert!(json.get("messages").get("warnings").list().is_empty());
    assert_eq!(json.get("source").text(), "run.log");
}

#[test]
fn json_answer_fits_and_parses_and_full_lifts_the_cap() {
    let repo = TempRepo::new("budget-json-full");
    let log = mixed_log(120, 150, true, 2);
    let json = digest(&repo, &log, &["--format", "json"]);
    sound(&json, 1);
    assert_eq!(json.stdout.lines().count(), 1, "{}", json.output());
    let outcome = parse(&json.stdout);
    assert_eq!(outcome.get("verdict").text(), "REFUSED");
    assert_eq!(outcome.get("code").text(), "digest-failed");
    assert!(outcome
        .get("reason")
        .text()
        .contains("240 errors and 3 failed tests"));

    let full = digest(&repo, &log, &["--full"]);
    assert_eq!(full.code, 1);
    assert!(full.stdout.len() > LIMIT);
    assert_eq!(lines_with(&full, "error[").len(), 120);
    assert!(full
        .stdout
        .contains("(×2, at src/e.rs:1:5, src/e.rs:1001:5)"));
    assert_eq!(lines_with(&full, "failed ").len(), 3);
    assert_eq!(lines_with(&full, "warning[").len(), 150);
    assert!(lines_with(&full, "shown ").is_empty());
    let all = digest(&repo, &log, &["--full", "--format", "json"]);
    let all = answer_of(&all);
    let all = all.get("data").get("digest");
    assert_eq!(
        (
            all.get("shown").number(),
            all.get("total").number(),
            all.get("truncated").flag()
        ),
        // 120 ошибок на двух местах каждая — 240 записей, 3 упавших, 150 предупреждений.
        (Some(393), Some(393), false)
    );
    // Малый журнал не помечен усечённым и без подвала.
    let small = digest(&repo, &mixed_log(3, 2, false, 1), &[]);
    assert!(
        lines_with(&small, "shown ").is_empty(),
        "{}",
        small.output()
    );
    let small = digest(&repo, &mixed_log(3, 2, false, 1), &["--format", "json"]);
    assert!(!answer_of(&small)
        .get("data")
        .get("digest")
        .get("truncated")
        .flag());
}

#[test]
fn a_multibyte_character_is_never_cut() {
    let repo = TempRepo::new("budget-cyrillic");
    // Заголовки длиной от 140 до 170 русских букв (280–340 байт) пересекают
    // границу поля, а сотня таких сообщений — границу ответа.
    for letters in 140..170 {
        let mut log = String::new();
        for i in 0..100 {
            let head = format!("{}{i:03}", "ж".repeat(letters));
            log.push_str(&short("error", Some("E0425"), &head, "src/e.rs", i + 1));
        }
        let run = digest(&repo, &log, &[]);
        sound(&run, 1);
        let json = digest(&repo, &log, &["--format", "json"]);
        sound(&json, 1);
        parse(&json.stdout);
    }
    let one = digest(
        &repo,
        &short("error", Some("E0425"), &"ы".repeat(400), "a.rs", 1),
        &[],
    );
    assert!(one.stdout.contains('…'), "{}", one.output());
    sound(&one, 1);
}

const SKIPPED_FAIL: &str = r#"    Finished `test` profile [unoptimized + debuginfo] target(s) in 12.54s
────────────
 Nextest run ID f4f9af81-dba5-41d4-861f-5f37cff3f9cf with nextest profile: quiet
    Starting 1 tests across 1 binary (708 tests skipped)
        FAIL [   0.015s] (1/1) helper::bin/audit decoder::tests::round_trip
  stderr ───

    thread 'decoder::tests::round_trip' (4111787) panicked at helper/src/decoder.rs:247:13:
    boom
    note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

────────────
     Summary [   0.023s] 1 tests run: 0 passed, 1 failed, 708 skipped
        FAIL [   0.015s] (1/1) helper::bin/audit decoder::tests::round_trip
error: test run failed
"#;

const IGNORED_OK: &str = "running 2 tests\ntest a ... ok\ntest b ... ignored\n\ntest result: ok. 1 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out;\n";

#[test]
fn skipped_tests_of_nextest_are_called_skipped_and_ignored_stay_ignored() {
    let repo = TempRepo::new("budget-skipped");
    let nextest = digest(&repo, SKIPPED_FAIL, &[]);
    assert!(
        nextest
            .stdout
            .contains("passed 0, skipped 708, suppressed "),
        "{}",
        nextest.output()
    );
    assert!(!nextest.stdout.contains("ignored"), "{}", nextest.output());
    let libtest = digest(&repo, IGNORED_OK, &[]);
    assert!(
        libtest.stdout.contains("passed 1, ignored 3, suppressed "),
        "{}",
        libtest.output()
    );
    // Оба в одном каталоге: печатаются оба, а поля JSON не меняются.
    repo.write("both/1.log", IGNORED_OK);
    repo.write("both/2.log", SKIPPED_FAIL);
    let both = repo.tool(&["digest", "both"]);
    assert!(
        both.stdout
            .contains("passed 1, ignored 3, skipped 708, suppressed "),
        "{}",
        both.output()
    );
    let json = repo.tool(&["digest", "both", "--format", "json"]);
    let json = answer_of(&json);
    let json = json.get("data").get("digest");
    assert_eq!(json.get("ignored").number(), Some(711));
    assert_eq!(json.get("passed").number(), Some(1));
    assert!(!json.keys().contains(&"skipped"));
}

#[test]
fn six_hundred_unread_files_are_cut_and_named_by_count() {
    let repo = TempRepo::new("budget-unread");
    for i in 0..600 {
        repo.write(
            &format!("logs/некий-длинный-файл-журнала-{i:03}.txt"),
            "проза, а не журнал cargo\n",
        );
    }
    // Все непонятны и провала нет: отказ называет три файла и число остальных.
    let refused = repo.tool(&["digest", "logs"]);
    sound(&refused, 2);
    let last = refused.verdict();
    assert!(last.starts_with("DIGEST NOT UNDERSTOOD: "), "{last}");
    assert!(
        last.contains(", and 597 more hold no recognized structure"),
        "{last}"
    );
    // Рядом понятый журнал с одной ошибкой: провал назван, нечитанные урезаны.
    repo.write(
        "logs/zz.log",
        &short("error", Some("E0308"), "mismatched types", "src/a.rs", 5),
    );
    let named = repo.tool(&["digest", "logs"]);
    sound(&named, 1);
    let footer = named.stdout.lines().rev().nth(1).unwrap_or_default();
    assert!(footer.starts_with("shown "), "{footer}");
    assert!(
        footer.contains("of 601 entries (1 error, 0 failed tests, 0 warnings in all)"),
        "{footer}"
    );
    let json = repo.tool(&["digest", "logs", "--format", "json"]);
    sound(&json, 1);
    let outcome = answer_of(&json);
    let digest = outcome.get("data").get("digest");
    assert_eq!(digest.get("total").number(), Some(601));
    assert_eq!(
        digest.get("unread").list().len() + digest.get("messages").get("errors").list().len(),
        digest.get("shown").number().expect("shown")
    );
}
