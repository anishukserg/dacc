//! Машинная форма `cargo dacc run --format json` (решение 73, работа
//! w-dacc-run): последняя строка — `dacc-outcome` команды `run`, а в `data` —
//! глагол, код cargo, путь журнала и объект `dacc-digest` тем же кодом, что у
//! `cargo dacc digest`, чтобы агент не разбирал текст.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;

use common::json::{parse, Json};
use common::{tool_at, TempRepo};
use std::fs;

fn probe(name: &str, lib: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write("src/lib.rs", lib);
    repo
}

fn number(value: &Json) -> usize {
    match value {
        Json::Number(text) => text.parse().expect("число"),
        other @ (Json::Null | Json::Bool(_) | Json::Text(_) | Json::List(_) | Json::Object(_)) => {
            panic!("{other:?} не число")
        }
    }
}

#[test]
fn a_success_carries_the_verb_the_code_the_log_and_the_digest() {
    let repo = probe(
        "run-json-ok",
        "pub fn add(a: u32, b: u32) -> u32 {\n    a + b\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn adds() {\n        assert_eq!(super::add(2, 2), 4);\n    }\n}\n",
    );
    let run = tool_at(&repo.root, &["run", "test", "--format", "json"], &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    // Только машинная форма: человеческих строк нет.
    assert_eq!(run.stdout.lines().count(), 1, "{}", run.output());
    let outcome = parse(run.verdict());
    assert_eq!(outcome.get("schema").text(), "dacc-outcome");
    assert_eq!(outcome.get("command").text(), "run");
    assert_eq!(outcome.get("verdict").text(), "OK");
    let data = outcome.get("data");
    assert_eq!(data.get("verb").text(), "test");
    assert_eq!(number(data.get("cargo_code")), 0);
    let log = data.get("log").text();
    assert!(log.contains("dacc-run/test-"), "{log}");
    assert!(fs::read_to_string(log)
        .expect("журнал")
        .contains("build-finished"));
    let digest = data.get("digest");
    assert_eq!(digest.get("schema").text(), "dacc-digest");
    assert_eq!(digest.get("source").text(), log);
    assert_eq!(number(digest.get("passed")), 1);
    assert_eq!(number(digest.get("errors")), 0);
    assert!(matches!(digest.get("ok"), Json::Bool(true)));
}

#[test]
fn a_failure_carries_the_errors_of_the_digest_and_the_code_of_cargo() {
    let repo = probe(
        "run-json-failed",
        "pub fn first() -> u32 {\n    \"one\"\n}\n",
    );
    // Формат до глагола: тот же исход.
    let run = tool_at(&repo.root, &["run", "--format", "json", "check"], &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    let outcome = parse(run.verdict());
    assert!(matches!(outcome.get("ok"), Json::Bool(false)));
    assert_eq!(outcome.get("verdict").text(), "FAIL");
    assert_eq!(outcome.get("code").text(), "run-failed");
    let data = outcome.get("data");
    assert_eq!(data.get("verb").text(), "check");
    assert_eq!(number(data.get("cargo_code")), 101);
    let digest = data.get("digest");
    assert_eq!(number(digest.get("errors")), 1);
    let error = &digest.get("messages").get("errors").list()[0];
    assert_eq!(error.get("code").text(), "E0308");
    assert_eq!(error.get("file").text(), "src/lib.rs");
    assert_eq!(number(error.get("line")), 2);
    assert_eq!(error.get("head").text(), "mismatched types");
    // Digest назвал причину: хвост журнала в данных не нужен.
    assert!(
        data.keys().iter().all(|key| *key != "tail"),
        "{:?}",
        data.keys()
    );
}

#[test]
fn a_failed_test_run_names_the_test_in_the_digest() {
    let repo = probe(
        "run-json-test-failed",
        "pub fn add(a: u32, b: u32) -> u32 {\n    a + b\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn boom() {\n        assert_eq!(super::add(2, 2), 5);\n    }\n}\n",
    );
    let run = tool_at(&repo.root, &["run", "test", "--format", "json"], &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    let outcome = parse(run.verdict());
    let failed = outcome.get("data").get("digest").get("failed");
    assert_eq!(failed.column("name"), ["tests::boom"]);
    assert_eq!(failed.column("place"), ["src/lib.rs:9:9"]);
}

#[test]
fn tests_ran_is_a_field_of_the_test_verb_only() {
    let repo = probe(
        "run-json-tests-ran",
        "pub fn add(a: u32, b: u32) -> u32 {\n    a + b\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn adds() {\n        assert_eq!(super::add(2, 2), 4);\n    }\n}\n",
    );
    let ran = |args: &[&str]| -> Option<bool> {
        let run = tool_at(&repo.root, args, &[]);
        assert_eq!(run.code, 0, "{}", run.output());
        let outcome = parse(run.verdict());
        let data = outcome.get("data");
        if data.keys().contains(&"tests_ran") {
            match data.get("tests_ran") {
                Json::Bool(flag) => Some(*flag),
                other @ (Json::Null
                | Json::Number(_)
                | Json::Text(_)
                | Json::List(_)
                | Json::Object(_)) => panic!("{other:?} не булево"),
            }
        } else {
            None
        }
    };
    assert_eq!(ran(&["run", "test", "--format", "json"]), Some(true));
    assert_eq!(
        ran(&["run", "test", "--no-run", "--format", "json"]),
        Some(false)
    );
    assert_eq!(
        ran(&["run", "test", "no_such_test", "--format", "json"]),
        Some(false)
    );
    for verb in ["check", "build", "doc"] {
        assert_eq!(ran(&["run", verb, "--format", "json"]), None, "{verb}");
    }
}
