//! Отчёт о прогоне `cargo dacc run` (решение 73, работа w-dacc-run): digest
//! журнала тем же кодом, что у отказа шага калитки, путь к журналу и вердикт.
//! Текст человеку; с `--format json` в данные исхода ложатся глагол, код cargo,
//! путь журнала и объект `dacc-digest`, а текст молчит.

use super::digest::{self, Counts, Data};
use super::run_args;
use crate::format::string;
use crate::{code, outcome};
use std::fs;
use std::path::Path;
use std::process::ExitStatus;

/// Печатает отчёт и возвращает код выхода: решает cargo, а не digest.
pub(super) fn report(verb: &str, status: ExitStatus, log: &Path, json: bool) -> u8 {
    let bytes = fs::read(log).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let digest = digest::read(&text);
    let source = log.display().to_string();
    // Прогон тестов (cargo test, nextest), где ни один тест не шёл, об этом так
    // и говорит; у остальных глаголов нет счёта, и журнал без тестов о них молчит.
    let tests = run_args::runs_tests(verb);
    let counts = if tests {
        Counts::Checked
    } else {
        Counts::Named
    };
    let cargo_code = status.code();
    outcome::data("verb", string(verb));
    outcome::data(
        "cargo_code",
        cargo_code.map_or_else(|| "null".to_owned(), |code| code.to_string()),
    );
    outcome::data("log", string(&source));
    if tests {
        outcome::data("tests_ran", digest::tests_ran(&digest).to_string());
    }
    outcome::data(
        "digest",
        Data {
            files: 1,
            source: &source,
            digest: &digest,
            unread: &[],
        }
        .json(),
    );
    if status.success() {
        if !json {
            digest::print_log(&digest, &text, log, counts);
            println!("RUN OK {verb}");
        }
        return 0;
    }
    // Провал без причины недопустим: если digest ничего не назвал (ошибка
    // манифеста, cargo не понял аргумент, процесс убит), показаны последние
    // строки журнала.
    let named = digest::names_failure(&digest);
    let tail = if named {
        Vec::new()
    } else {
        digest::tail(&text)
    };
    let how = cargo_code.map_or_else(|| "signal".to_owned(), |code| format!("cargo code {code}"));
    if json {
        if !named {
            let lines: Vec<String> = tail.iter().map(|line| string(line)).collect();
            outcome::data("tail", format!("[{}]", lines.join(",")));
        }
    } else {
        if named {
            digest::print_log(&digest, &text, log, counts);
        } else {
            println!("the digest names no error or failed test; the last lines of the log:");
            for line in &tail {
                println!("{line}");
            }
            println!("source: {source}");
        }
        println!("RUN FAILED {verb} ({how})");
    }
    outcome::failed(code::RUN_FAILED, &format!("cargo {verb} ended with {how}"));
    1
}
