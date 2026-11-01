//! Отчёт о прогоне `cargo dacc run` (решение 73, работа w-dacc-run): digest
//! журнала тем же кодом, что у отказа шага калитки, путь к журналу и вердикт.
//! Текст человеку; с `--format json` в данные исхода ложатся глагол, код cargo,
//! путь журнала и объект `dacc-digest`, а текст молчит. Весь ответ — не больше
//! потолка (RFC-0004, работа w-access-budgets): строка `log:`, перечень и
//! вердикт делят его, а остальное журнал держит целиком — путь назван, и
//! `cargo dacc digest <журнал> --full` снимает потолок.

use super::digest::{self, Counts};
use super::digest_view::Data;
use super::form::ACCESS_LIMIT;
use super::run_args;
use crate::format::string;
use crate::{code, outcome};
use std::fs;
use std::path::Path;
use std::process::ExitStatus;

/// Сколько байт ответа отдано хвосту журнала, когда digest ничего не назвал.
const TAIL_ROOM: usize = 1536;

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
    // Уже напечатано до отчёта: строка `log:` раннера (в машинной форме она на
    // stderr и стандартный вывод не занимает).
    let printed = if json {
        0
    } else {
        format!("log: {source}\n").len()
    };
    // Провал без причины недопустим: если digest ничего не назвал (ошибка
    // манифеста, cargo не понял аргумент, процесс убит), показаны последние
    // строки журнала.
    let named = digest::names_failure(&digest);
    let how = cargo_code.map_or_else(|| "signal".to_owned(), |code| format!("cargo code {code}"));
    let (verdict, exit) = if status.success() {
        (format!("RUN OK {verb}"), 0)
    } else {
        outcome::failed(code::RUN_FAILED, &format!("cargo {verb} ended with {how}"));
        (format!("RUN FAILED {verb} ({how})"), 1)
    };
    let (dropped, tail) = if exit == 1 && !named {
        digest::tail_within(&text, TAIL_ROOM, json)
    } else {
        (0, Vec::new())
    };
    if json {
        if exit == 1 && !named {
            let lines: Vec<String> = tail.iter().map(|line| string(line)).collect();
            outcome::data("tail", format!("[{}]", lines.join(",")));
        }
        let room = outcome::headroom("run", exit, "digest", ACCESS_LIMIT);
        outcome::data(
            "digest",
            Data {
                files: 1,
                source: &source,
                digest: &digest,
                unread: &[],
            }
            .json(Some(room)),
        );
        return exit;
    }
    if exit == 0 || named {
        digest::print_log(&digest, &text, log, counts, printed + verdict.len() + 1);
    } else {
        println!("the digest names no error or failed test; the last lines of the log:");
        if dropped > 0 {
            println!("… {dropped} earlier lines");
        }
        for line in &tail {
            println!("{line}");
        }
        println!("source: {source}");
    }
    println!("{verdict}");
    exit
}
