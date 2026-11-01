//! `cargo dacc digest <file|directory> [--format json]` — ридер журналов
//! диагностики (решение 71, работы w-digest-reader, w-digest-nextest): читает
//! уже существующие журналы — сохранённый вывод cargo с `--message-format=json`
//! либо `short`, вывод `cargo test` и `cargo nextest run`, лог шага калитки,
//! CI-лог, — ничего не запускает и ничего не пишет. Работает в любом
//! cargo-дереве, до внедрения реестра: ни git, ни реестр не нужны.
//!
//! Аргумент — файл либо каталог: каталог читается рекурсивно, все обычные
//! файлы по порядку имени, журналы сворачиваются в один digest (режим
//! reports-каталога прогона). Различные сообщения ошибки — по одному с кодом,
//! главным спаном и заголовком; повторы и производные — счётчиком;
//! предупреждения — кодами со счётчиками; упавшие тесты — именами с местом и
//! сутью паники, прошедшие — счётчиком. Digest всегда называет точное число
//! свёрнутых строк и источник — путь журнала (ограничение решения 71: digest
//! без них — отказ формы, а не молчание).
//!
//! Вывод: человеку — перечень, строка `source:` и вердикт последней строкой
//! (`DIGEST OK`, `DIGEST FAILED: <сводка>` либо `DIGEST NOT UNDERSTOOD`; о
//! тестах журнал, который их не называет, молчит — ни «passed 0», ни «0 passed»); с
//! `--format json` последняя строка — `dacc-outcome`, данные лежат в его
//! `data.digest` объектом `dacc-digest`. Коды выхода: 0 — журнал без ошибок и
//! упавших, 1 — ошибки или упавшие есть, 2 — дурное использование, нечитаемый
//! путь или нечитанный файл при отсутствии названного провала (охрана «не
//! понял ничего»: нераспознанное не читается как чистое). Охрана судит каждый
//! файл, а не их сумму; при названном провале нечитанные файлы называются
//! строками `not understood:` и ключом `unread` объекта `dacc-digest`. Журнал
//! без непустых строк пуст и читается как чистый: успешный `cargo build -q`
//! не печатает ничего.
//!
//! Тот же разбор и ту же печать берёт раннер `cargo dacc run` (решение 73):
//! `read`, `print_log` и `Data` — общие, а раннер лишь решает, говорить ли
//! о тестах, и берёт код выхода у cargo, а не у digest.

use super::digest_json;
use super::digest_parse::{self, Digest};
use super::digest_text;
use super::scan_args;
use crate::format::Format;
use crate::work::{usage, Refusal};
use crate::{code, outcome};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

const FORM: &str = "digest <file|directory> [--format json]";

pub(super) fn run(args: &[OsString]) -> Result<u8, Refusal> {
    let scan = scan_args(args, FORM)?;
    if scan.status.is_some() || scan.file.is_some() || scan.check {
        return Err(usage(code::USAGE, FORM));
    }
    if scan.format == Format::Xml {
        return Err(usage(
            code::FORMAT_CHOICE,
            "xml is supported by map and where",
        ));
    }
    let Some(source) = scan.position else {
        return Err(usage(code::USAGE, FORM));
    };
    let json = scan.format == Format::Json;
    let path = PathBuf::from(&source);
    if !path.exists() {
        return Err(usage(
            code::FILE_NOT_READ,
            format!("digest: {source} not found"),
        ));
    }
    let mut files = Vec::new();
    collect(&path, &mut files)?;
    if files.is_empty() {
        return Err(usage(
            code::FILE_NOT_READ,
            format!("digest: {source} holds no regular files"),
        ));
    }
    let mut digest = Digest::default();
    // Нечитанные файлы: непустые, без единой распознанной структуры. Охрана
    // судит каждый файл, а не их сумму: соседний понятый файл не покрывает
    // непонятый.
    let mut unread: Vec<String> = Vec::new();
    for file in &files {
        let text = fs::read(file).map_err(|error| {
            usage(
                code::FILE_NOT_READ,
                format!("digest: {} not read: {error}", file.display()),
            )
        })?;
        let one = digest_parse::parse(&String::from_utf8_lossy(&text));
        if !one.understood && one.suppressed > 0 {
            unread.push(file.display().to_string());
        }
        digest.absorb(one);
    }
    // Судьба производных (каскад, итог cargo) решается один раз на весь digest.
    digest.settle();
    let failures = digest.errors.iter().map(|msg| msg.count).sum::<usize>();
    let failed_tests = digest.failed.len();
    // Охрана «не понял ничего»: нечитанное при отсутствии названного провала —
    // отказ, а не молчаливая чистота. Названный провал остаётся вердиктом
    // FAILED, нечитанные файлы при этом называются.
    if failures == 0 && failed_tests == 0 && !unread.is_empty() {
        let (names, verb) = (
            unread.join(", "),
            if unread.len() == 1 { "holds" } else { "hold" },
        );
        let reason = format!(
            "digest: {names} {verb} no recognized structure (not a cargo log, a gate log, a libtest run or a CI log)"
        );
        outcome::refused(code::DIGEST_NOT_UNDERSTOOD, &reason);
        if !json {
            println!("DIGEST NOT UNDERSTOOD: {names} {verb} no recognized structure");
        }
        return Ok(2);
    }
    let data = Data {
        files: files.len(),
        source: &source,
        digest: &digest,
        unread: &unread,
    };
    outcome::data("digest", data.json());
    if !json {
        print(&digest, &files, &source, &unread, Counts::Named);
    }
    if failures == 0 && failed_tests == 0 {
        if !json {
            // Журнал без тестов (сборка, check) о прошедших молчит: «0 passed»
            // было бы утверждением, которого журнал не делал.
            if tests_ran(&digest) {
                println!("DIGEST OK (no errors; {} passed)", digest.passed);
            } else {
                println!("DIGEST OK (no errors)");
            }
        }
        return Ok(0);
    }
    let noun = |n: usize, one: &str, many: &str| {
        if n == 1 {
            format!("{n} {one}")
        } else {
            format!("{n} {many}")
        }
    };
    let mut summary = Vec::new();
    if failures > 0 {
        summary.push(noun(failures, "error", "errors"));
    }
    if failed_tests > 0 {
        summary.push(noun(failed_tests, "failed test", "failed tests"));
    }
    outcome::refused(
        code::DIGEST_FAILED,
        &format!("the log names {}", summary.join(" and ")),
    );
    if !json {
        println!("DIGEST FAILED: {}", summary.join(", "));
    }
    Ok(1)
}

/// Сколько последних строк журнала вне структурных сообщений показывать после
/// digest, когда у корня нет спана.
const CONTEXT_LINES: usize = 12;

/// Сколько ошибок без спана показывать полным rendered и сколько строк каждой:
/// у ошибки линковки причина — «= note: …» после длинной строки команды.
const RENDERED_MESSAGES: usize = 3;
const RENDERED_LINES: usize = 14;

/// Digest журнала шага калитки вместо окна строк (решение 71, w-gate-diag):
/// тот же перечень и те же строки `suppressed` и `source:`, что у команды, без
/// вердикта — отказ шага называет сама калитка. Корень без спана (паника
/// build.rs, бинарник, упавший по сигналу) в диагностиках rustc не живёт: его
/// причина — текст рядом, и она идёт следом, последними строками журнала вне
/// структурных сообщений. `false` — ридеру показать нечего (журнал не cargo
/// либо в нём нет ни ошибки, ни упавшего теста), и калитка показывает окно.
pub(crate) fn show_log(log: &Path) -> bool {
    let Ok(bytes) = fs::read(log) else {
        return false;
    };
    let text = String::from_utf8_lossy(&bytes);
    let Some(digest) = failure_digest(&text) else {
        return false;
    };
    print_log(&digest, &text, log, Counts::Named);
    true
}

/// Digest журнала, если ему есть что сказать об отказе: журнал cargo с ошибкой
/// или упавшим тестом.
fn failure_digest(text: &str) -> Option<Digest> {
    let digest = read(text);
    names_failure(&digest).then_some(digest)
}

/// Разбор одного журнала в готовый digest: производные уже свёрнуты. Один
/// разбор кормит и текст, и машинную форму раннера (решение 73).
pub(super) fn read(text: &str) -> Digest {
    let mut digest = digest_parse::parse(text);
    digest.settle();
    digest
}

/// Называет ли digest провал: ошибку или упавший тест. Без распознанной
/// структуры не бывает ни того, ни другого: одной проверки пустоты хватает.
pub(super) fn names_failure(digest: &Digest) -> bool {
    !digest.errors.is_empty() || !digest.failed.is_empty()
}

/// Что итоговая строка digest говорит о тестах.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Counts {
    /// Счёт, пока журнал называет тесты; иначе ни слова: журнал сборки о тестах
    /// молчит, и «passed 0» было бы утверждением, которого журнал не делал
    /// (команда digest, отказ шага калитки, глаголы раннера без тестов).
    Named,
    /// Счёт, а когда ни один тест не шёл — «no test ran»: пустая проверка не
    /// бывает зелёной (прогон тестов раннером, решение 73).
    Checked,
}

/// Шёл ли хоть один тест: прошедший, упавший либо игнорированный. Пропущенные
/// nextest (`skipped` — игнорированные и отфильтрованные вместе) в `ignored`
/// считаются, но шедшими не считаются: «0 tests run, 16 skipped» — пустой прогон.
pub(super) fn tests_ran(digest: &Digest) -> bool {
    digest.passed + digest.ignored.saturating_sub(digest.skipped) + digest.failed.len() > 0
}

/// Digest одного журнала для человека: перечень, затем для ошибок без спана их
/// причина — `rendered` и хвост журнала вне структурных сообщений. `counts` —
/// что перечень говорит о тестах.
pub(super) fn print_log(digest: &Digest, text: &str, log: &Path, counts: Counts) {
    let source = log.display().to_string();
    print(digest, &[log.to_owned()], &source, &[], counts);
    if digest.errors.iter().any(|msg| msg.file.is_empty()) {
        let rendered = digest_json::spanless_rendered(text);
        if !rendered.is_empty() {
            println!("errors without a span, as the compiler rendered them:");
            for body in rendered.iter().take(RENDERED_MESSAGES) {
                for line in body.lines().take(RENDERED_LINES) {
                    println!("{}", digest_text::squeeze(line));
                }
            }
        }
        println!("log tail outside the structured messages:");
        for line in context_lines(text) {
            println!("{line}");
        }
    }
}

/// Последние строки журнала, ужатые до поля digest: причина провала, о котором
/// digest сказать нечего.
pub(super) fn tail(text: &str) -> Vec<String> {
    context_lines(text)
        .into_iter()
        .map(digest_text::squeeze)
        .collect()
}

/// Последние непустые строки журнала, кроме строк-объектов JSON cargo.
fn context_lines(text: &str) -> Vec<&str> {
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with("{\"reason\":"))
        .collect();
    lines[lines.len().saturating_sub(CONTEXT_LINES)..].to_vec()
}

/// Перечень для человека: различное — по строке, счётчики — итогом. `counts` —
/// что итог говорит о тестах.
#[dacc_derive::doc_anchor(id = "digest-names-source-and-suppressed")]
fn print(digest: &Digest, files: &[PathBuf], source: &str, unread: &[String], counts: Counts) {
    for msg in &digest.errors {
        print_msg("error", msg);
    }
    for msg in &digest.warnings {
        print_msg("warning", msg);
    }
    for fail in &digest.failed {
        let place = if fail.place.is_empty() {
            String::new()
        } else {
            format!(" at {}", fail.place)
        };
        let detail = if fail.detail.is_empty() {
            String::new()
        } else {
            format!(" — {}", fail.detail)
        };
        println!("failed {}{place}{detail}", fail.name);
    }
    let counts = match (counts, tests_ran(digest)) {
        (Counts::Checked, false) => "no test ran, ".to_owned(),
        (_, true) => format!("passed {}, ignored {}, ", digest.passed, digest.ignored),
        (Counts::Named, false) => String::new(),
    };
    println!(
        "{counts}suppressed {} of {} lines in {} file{}",
        digest.suppressed,
        digest.lines,
        files.len(),
        if files.len() == 1 { "" } else { "s" }
    );
    for file in unread {
        println!("not understood: {file}");
    }
    println!("source: {source}");
}

fn print_msg(kind: &str, msg: &digest_parse::Msg) {
    let code = msg.code.as_deref().unwrap_or("-");
    let place = if msg.file.is_empty() {
        String::new()
    } else {
        format!(" {}:{}", msg.file, msg.line)
    };
    let count = if msg.count == 1 {
        String::new()
    } else {
        format!(" ×{}", msg.count)
    };
    println!("{kind}[{code}]{place} {}{count}", msg.head);
}

/// Файл — сам собой; каталог — обычные файлы под ним, по порядку пути.
fn collect(path: &Path, files: &mut Vec<PathBuf>) -> Result<(), Refusal> {
    if path.is_file() {
        files.push(path.to_owned());
        return Ok(());
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(path)
        .map_err(|error| {
            usage(
                code::FILE_NOT_READ,
                format!("digest: {} not read: {error}", path.display()),
            )
        })?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    entries.sort();
    for entry in entries {
        if entry.is_dir() {
            collect(&entry, files)?;
        } else if entry.is_file() {
            files.push(entry);
        }
    }
    Ok(())
}

/// Поля объекта `dacc-digest`, значения `data.digest` исхода.
pub(super) struct Data<'a> {
    pub(super) files: usize,
    pub(super) source: &'a str,
    pub(super) digest: &'a Digest,
    pub(super) unread: &'a [String],
}

impl Data<'_> {
    #[dacc_derive::doc_anchor(id = "digest-json-names-source-and-suppressed")]
    pub(super) fn json(&self) -> String {
        let string = crate::format::string;
        let msgs = |list: &[digest_parse::Msg]| {
            list.iter()
                .map(|msg| {
                    format!(
                        "{{\"code\":{},\"file\":{},\"line\":{},\"column\":{},\"head\":{},\"count\":{}}}",
                        optional_code(msg.code.as_deref()),
                        string(&msg.file),
                        msg.line,
                        msg.column,
                        string(&msg.head),
                        msg.count
                    )
                })
                .collect::<Vec<_>>()
                .join(",")
        };
        let failed = self
            .digest
            .failed
            .iter()
            .map(|fail| {
                format!(
                    "{{\"name\":{},\"place\":{},\"detail\":{}}}",
                    string(&fail.name),
                    string(&fail.place),
                    string(&fail.detail)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let errors: usize = self.digest.errors.iter().map(|msg| msg.count).sum();
        format!(
            "{{\"schema\":\"dacc-digest\",\"ok\":{},\"files\":{},\"source\":{},\"lines\":{},\"errors\":{},\"warnings\":{},\"messages\":{{\"errors\":[{}],\"warnings\":[{}]}},\"failed_tests\":{},\"failed\":[{}],\"passed\":{},\"ignored\":{},\"suppressed\":{},\"unread\":[{}]}}",
            errors == 0 && self.digest.failed.is_empty(),
            self.files,
            string(self.source),
            self.digest.lines,
            errors,
            self.digest.warnings.iter().map(|msg| msg.count).sum::<usize>(),
            msgs(&self.digest.errors),
            msgs(&self.digest.warnings),
            self.digest.failed.len(),
            failed,
            self.digest.passed,
            self.digest.ignored,
            self.digest.suppressed,
            self.unread
                .iter()
                .map(|file| string(file))
                .collect::<Vec<_>>()
                .join(",")
        )
    }
}

/// Код сообщения: `null` без кода, строка — с кодом.
fn optional_code(code: Option<&str>) -> String {
    match code {
        Some(code) => crate::format::string(code),
        None => "null".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_log_with_nothing_to_say_gives_no_digest() {
        // Не cargo: `cargo fmt --check`.
        assert!(failure_digest("Diff in src/lib.rs:1:\n-pub fn a()->u32{1}\n").is_none());
        // Cargo, но ни ошибки, ни упавшего теста: процесс убит до первой
        // диагностики.
        let killed = "{\"reason\":\"compiler-artifact\",\"package_id\":\"p\"}\n";
        assert!(failure_digest(killed).is_none());
        assert!(failure_digest("").is_none());
    }

    #[test]
    fn skipped_tests_of_nextest_are_counted_but_are_not_tests_that_ran() {
        let skipped = "Nextest run ID x with nextest profile: default\n\
                       Starting 0 tests across 2 binaries (16 tests skipped)\n\
                       \x20    Summary [   0.000s] 0 tests run: 0 passed, 16 skipped\n";
        // «0 tests run: 0 passed, 16 skipped»: пропущенные посчитаны, ничего не шло.
        let digest = digest_parse::parse(skipped);
        assert_eq!((digest.passed, digest.ignored, digest.skipped), (0, 16, 16));
        assert!(!tests_ran(&digest));
        // Игнорированный тест libtest в том же журнале — тест, который назван.
        assert!(tests_ran(&digest_parse::parse(&format!(
            "{skipped}test a ... ignored\n"
        ))));
        assert!(tests_ran(&digest_parse::parse("test a ... ignored\n")));
        assert!(tests_ran(&digest_parse::parse("test a ... ok\n")));
        assert!(tests_ran(&digest_parse::parse("test a ... FAILED\n")));
        assert!(!tests_ran(&digest_parse::parse(
            "    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.4s\n"
        )));
    }

    #[test]
    fn a_cargo_error_gives_a_digest() {
        let digest = failure_digest("error[E0308]: mismatched types\n --> src/lib.rs:2:5\n")
            .expect("ошибка с кодом");
        assert_eq!(digest.errors.len(), 1);
    }

    #[test]
    fn the_context_is_the_tail_outside_the_json_messages() {
        let mut text = String::from("{\"reason\":\"compiler-artifact\"}\n");
        for n in 1..=20 {
            text.push_str(&format!("line {n}\n\n"));
        }
        text.push_str("{\"reason\":\"build-finished\",\"success\":false}\n");
        let tail = context_lines(&text);
        assert_eq!(tail.len(), CONTEXT_LINES);
        assert_eq!(tail.first(), Some(&"line 9"));
        assert_eq!(tail.last(), Some(&"line 20"));
    }
}
