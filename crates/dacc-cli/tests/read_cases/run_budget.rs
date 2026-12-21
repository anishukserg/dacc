//! Потолок ответа `cargo dacc run` (RFC-0004, решение 73, работа
//! w-access-budgets): строка `log:`, перечень и вердикт вместе — не больше 8192
//! байт, в JSON — весь исход; усечённый ответ называет журнал и `digest <журнал>
//! --full`. Подставной cargo печатает синтетические журналы.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;

use common::fake_cargo::FakeCargo;
use common::json::parse;
use common::{Run, TempRepo};

const LIMIT: usize = 8192;

/// Сообщение компилятора строкой JSON cargo: каждое — своё, с русским текстом.
fn message(level: &str, code: &str, i: usize) -> String {
    let head = format!("не найдено значение `значение_{i:04}` в этой области видимости");
    let shown = if code.is_empty() {
        String::new()
    } else {
        format!("[{code}]")
    };
    let name = if code.is_empty() {
        "null".to_owned()
    } else {
        format!("{{\"code\":\"{code}\"}}")
    };
    format!(
        "{{\"reason\":\"compiler-message\",\"message\":{{\"level\":\"{level}\",\"code\":{name},\"rendered\":\"{level}{shown}: {head}\\n --> src/m.rs:{}:5\\n\",\"spans\":[{{\"file_name\":\"src/m.rs\",\"line_start\":{},\"column_start\":5,\"is_primary\":true}}]}}}}\n",
        i + 1,
        i + 1
    )
}

fn emit(name: &str, log: &str, exit: &str, extra: &[&str]) -> Run {
    let repo = TempRepo::new(name);
    let fake = FakeCargo::new(&repo);
    repo.write("cargo.out", log);
    let out = repo.path("cargo.out").display().to_string();
    let mut args = vec!["run", "check"];
    args.extend_from_slice(extra);
    fake.tool(
        &repo.root,
        &args,
        "emit",
        &[("FAKE_OUTPUT", out.as_str()), ("FAKE_EXIT", exit)],
    )
}

fn sound(run: &Run, code: i32) {
    assert_eq!(run.code, code, "{}", run.output());
    assert!(
        run.stdout.len() <= LIMIT,
        "ответ длиной {}",
        run.stdout.len()
    );
    assert!(!run.stdout.contains('\u{fffd}'), "символ разрезан");
}

/// Инвариант RFC-0004 для digest и run (работа w-access-budgets): 400 различных
/// ошибок с русскими заголовками умещаются в 8192 байта и в тексте (вместе со
/// строкой `log:` и вердиктом), и в JSON (весь исход), а усечение названо
/// точными числами.
#[dacc_derive::doc_anchor(id = "digest-budget-enforced")]
#[test]
fn a_run_with_four_hundred_distinct_errors_answers_within_the_budget() {
    let log: String = (0..400).map(|i| message("error", "E0425", i)).collect();
    let text = emit("run-budget-text", &log, "101", &[]);
    sound(&text, 1);
    let lines: Vec<&str> = text.stdout.lines().collect();
    let path = lines[0]
        .strip_prefix("log: ")
        .expect("первая строка называет журнал");
    assert_eq!(text.verdict(), "RUN FAILED check (cargo code 101)");
    let footer = lines[lines.len() - 2];
    assert!(footer.starts_with("shown "), "{footer}");
    assert!(
        footer.contains("of 400 entries (400 errors, 0 failed tests, 0 warnings in all)"),
        "{footer}"
    );
    assert!(
        footer.ends_with(&format!("cargo dacc digest {path} --full")),
        "{footer}"
    );
    assert!(lines.contains(&format!("source: {path}").as_str()));

    let json = emit("run-budget-json", &log, "101", &["--format", "json"]);
    sound(&json, 1);
    assert_eq!(json.stdout.lines().count(), 1, "{}", json.output());
    let outcome = parse(&json.stdout);
    assert_eq!(outcome.get("verdict").text(), "FAIL");
    let digest = outcome.get("data").get("digest");
    assert_eq!(digest.get("errors").number(), Some(400));
    assert_eq!(digest.get("total").number(), Some(400));
    let shown = digest.get("shown").number().expect("shown");
    assert!(digest.get("truncated").flag() && shown < 400);
    assert_eq!(digest.get("messages").get("errors").list().len(), shown);
}

#[test]
fn a_clean_run_with_many_warnings_is_cut_before_its_verdict() {
    let log: String = (0..300).map(|i| message("warning", "", i)).collect();
    let run = emit("run-budget-ok", &log, "0", &[]);
    sound(&run, 0);
    assert_eq!(run.verdict(), "RUN OK check");
    let footer = run.stdout.lines().rev().nth(1).unwrap_or_default();
    assert!(
        footer.contains("of 300 entries (0 errors, 0 failed tests, 300 warnings in all)"),
        "{footer}"
    );
}

#[test]
fn the_log_tail_of_a_failure_without_a_named_cause_is_cut_to_the_budget() {
    let mut log = String::new();
    for i in 0..100 {
        log.extend([
            "строка хвоста ",
            &format!("{i:03}"),
            " ",
            &"ж".repeat(140),
            "\n",
        ]);
    }
    let text = emit("run-budget-tail", &log, "3", &[]);
    sound(&text, 1);
    assert!(text.stdout.contains("earlier lines"), "{}", text.output());
    assert!(
        text.stdout.contains("строка хвоста 099"),
        "{}",
        text.output()
    );
    assert_eq!(text.verdict(), "RUN FAILED check (cargo code 3)");
    let json = emit("run-budget-tail-json", &log, "3", &["--format", "json"]);
    sound(&json, 1);
    let outcome = parse(&json.stdout);
    assert!(!outcome.get("data").get("tail").list().is_empty());
}

/// У раннера нет `--full`: журнал прогона цел, а потолок снимает `digest <журнал>
/// --full`. Слово до первого `--` не уходит в cargo, а отказывается кодом
/// `run-arg-refused` (выход 2) и называет эту команду; после `--` оно — аргумент
/// тестового бинаря, как и прежде.
#[test]
fn full_is_refused_by_the_runner_and_names_the_digest_that_reads_the_log() {
    let repo = TempRepo::new("run-full-refused");
    let fake = FakeCargo::new(&repo);
    for args in [&["run", "test", "--full"][..], &["run", "check", "--full"]] {
        let run = fake.tool(&repo.root, args, "ok", &[]);
        assert_eq!(run.code, 2, "{args:?}: {}", run.output());
        assert!(run.output().contains("run-arg-refused"), "{}", run.output());
        assert!(
            run.stdout.contains("cargo dacc digest <log> --full"),
            "{}",
            run.output()
        );
        assert!(fake.args().is_empty(), "cargo не должен был стартовать");
    }
    let json = fake.tool(
        &repo.root,
        &["run", "test", "--full", "--format", "json"],
        "ok",
        &[],
    );
    assert_eq!(json.code, 2, "{}", json.output());
    let outcome = parse(json.verdict());
    assert_eq!(outcome.get("code").text(), "run-arg-refused");
    assert!(outcome
        .get("reason")
        .text()
        .contains("cargo dacc digest <log> --full"));
    // После `--` слово принадлежит тестовому бинарю.
    let after = fake.tool(&repo.root, &["run", "test", "--", "--full"], "ok", &[]);
    assert_eq!(after.code, 0, "{}", after.output());
    assert!(
        fake.args().contains(&"--full".to_owned()),
        "{:?}",
        fake.args()
    );
}
