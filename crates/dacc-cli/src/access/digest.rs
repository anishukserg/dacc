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
//! Ответ не больше [`ACCESS_LIMIT`] байт и в тексте, и в JSON (RFC-0004,
//! решение 73, работа w-access-budgets): сообщения с одинаковыми кодом и текстом
//! свёрнуты в одно — со счётчиком и первым местом, — а что не влезло, назвала
//! строка `shown X of Y` с путём к журналу и флагом `--full`, который снимает
//! потолок. Порядок записей и состав ответа — в [`super::digest_view`].
//!
//! Тот же разбор и ту же печать берёт раннер `cargo dacc run` (решение 73):
//! `read`, `print_log` и `Data` — общие, а раннер лишь решает, говорить ли
//! о тестах, и берёт код выхода у cargo, а не у digest.

use super::digest_json;
use super::digest_parse::{self, Digest};
use super::digest_text::squeeze;
use super::digest_view::Data;
use super::form::{clip, ACCESS_LIMIT};
use super::scan_args;
use crate::format::{string, Format};
use crate::render::{head_and_count, head_and_more};
use crate::work::{usage, Refusal};
use crate::{code, outcome};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

const FORM: &str = "digest <file|directory> [--full] [--format json]";

/// Разбор файлов в один digest и список нечитанных: непустых, без единой
/// распознанной структуры. Охрана судит каждый файл, а не их сумму: соседний
/// понятый файл не покрывает непонятый. Судьба производных (каскад, итог cargo)
/// решается один раз на весь digest.
fn read_files(files: &[PathBuf]) -> Result<(Digest, Vec<String>), Refusal> {
    let mut digest = Digest::default();
    let mut unread: Vec<String> = Vec::new();
    for file in files {
        let text = fs::read(file).map_err(|error| {
            usage(
                code::FILE_NOT_READ,
                format!("digest: {} not read: {error}", file.display()),
            )
        })?;
        let one =
            digest_parse::parse_named(&String::from_utf8_lossy(&text), &file.display().to_string());
        if !one.understood && one.suppressed > 0 {
            unread.push(file.display().to_string());
        }
        digest.absorb(one);
    }
    digest.settle();
    Ok((digest, unread))
}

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
    let (digest, unread) = read_files(&files)?;
    let failures = digest.errors.iter().map(|msg| msg.count).sum::<usize>();
    let failed_tests = digest.failed.len();
    // Охрана «не понял ничего»: нечитанное при отсутствии названного провала —
    // отказ, а не молчаливая чистота. Названный провал остаётся вердиктом
    // FAILED, нечитанные файлы при этом называются.
    if failures == 0 && failed_tests == 0 && !unread.is_empty() {
        let (names, verb) = (
            named_files(&unread),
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
    let (verdict, exit) = if failures == 0 && failed_tests == 0 {
        // Журнал без тестов (сборка, check) о прошедших молчит: «0 passed»
        // было бы утверждением, которого журнал не делал.
        let tests = if tests_ran(&digest) {
            format!("; {} passed", digest.passed)
        } else {
            String::new()
        };
        (format!("DIGEST OK (no errors{tests})"), 0)
    } else {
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
        (format!("DIGEST FAILED: {}", summary.join(", ")), 1)
    };
    if json {
        // Потолок судит весь исход: объект digest занимает то, что осталось от
        // конверта вокруг него.
        let room = (!scan.full).then(|| outcome::headroom("digest", exit, "digest", ACCESS_LIMIT));
        outcome::data("digest", data.json(room));
    } else {
        let room = (!scan.full).then(|| ACCESS_LIMIT.saturating_sub(verdict.len() + 1));
        print!("{}", data.text(Counts::Named, "", room));
        println!("{verdict}");
    }
    Ok(exit)
}

/// Имена нечитанных файлов в причине отказа: первые три, остальные числом.
fn named_files(unread: &[String]) -> String {
    const NAMED: usize = 3;
    let names: Vec<String> = unread.iter().map(|file| clip(file, 300)).collect();
    head_and_count(&names, NAMED, ", ")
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
    print_log(&digest, &text, log, Counts::Named, 0);
    true
}

/// Число прошедших тестов по итогу прогона nextest в журнале шага — строке `Summary [ … ] N tests
/// run: …` (решение 74, w-gate-nextest); `None` — журнала или итога нет. Нулевой итог (`0 tests
/// run`) тоже свидетельство прогона: дерево без тестов проходит, и число тогда нуль. Код выхода
/// команды шага о прогоне ничего не говорит: псевдоним `nextest` в `.cargo/config.toml` дерева
/// заменяет внешнюю подкоманду другой командой, и та выходит с нулём, не запустив ни одного
/// теста. Число берётся из журнала, как у `count_attacks`; тот же разбор, что у digest
/// (`Digest::passed`), а не второй поиск строки (работа w-gate-tests-floor).
pub(crate) fn nextest_passed(log: &Path) -> Option<usize> {
    let bytes = fs::read(log).ok()?;
    let digest = digest_parse::parse(&String::from_utf8_lossy(&bytes));
    (digest.summaries > 0).then_some(digest.passed)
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
/// что перечень говорит о тестах; `reserve` — сколько байт ответа занято до и
/// после перечня (строка `log:` раннера, вердикт): потолок судит весь ответ.
pub(super) fn print_log(digest: &Digest, text: &str, log: &Path, counts: Counts, reserve: usize) {
    let source = log.display().to_string();
    let data = Data {
        files: 1,
        source: &source,
        digest,
        unread: &[],
    };
    let room = Some(ACCESS_LIMIT.saturating_sub(reserve));
    print!("{}", data.text(counts, &extras(digest, text), room));
}

/// Сколько байт ответа отдано разделам после `source:` у ошибок без спана:
/// причине, как её напечатал компилятор, и хвосту журнала. Вне границы остаётся
/// строка о числе пропущенных строк.
const RENDERED_ROOM: usize = 1536;
const TAIL_ROOM: usize = 1024;

/// Разделы после `source:` для ошибок без спана: причина, как её напечатал
/// компилятор, и хвост журнала вне структурных сообщений. Пусто, когда у всех
/// ошибок есть спан.
pub(super) fn extras(digest: &Digest, text: &str) -> String {
    let mut out = String::new();
    if !digest.errors.iter().any(|msg| msg.file.is_empty()) {
        return out;
    }
    let rendered = digest_json::spanless_rendered(text);
    if !rendered.is_empty() {
        let lines: Vec<String> = rendered
            .iter()
            .take(RENDERED_MESSAGES)
            .flat_map(|body| body.lines().take(RENDERED_LINES).map(squeeze))
            .collect();
        out.push_str("errors without a span, as the compiler rendered them:\n");
        let shown = fitting(&lines, RENDERED_ROOM, false, false).len();
        let terminated: Vec<String> = lines.iter().map(|line| format!("{line}\n")).collect();
        out.push_str(&head_and_more(&terminated, shown, "", |rest| {
            format!("… {rest} more lines\n")
        }));
    }
    out.push_str("log tail outside the structured messages:\n");
    let (dropped, lines) = tail_within(text, TAIL_ROOM, false);
    if dropped > 0 {
        out.push_str(&format!("… {dropped} earlier lines\n"));
    }
    for line in lines {
        out.push_str(&format!("{line}\n"));
    }
    out
}

/// Начало списка строк, которое вместе с переводом строки (в JSON — с кавычками
/// и запятой) укладывается в `room` байт; при `from_end` — конец списка.
fn fitting(lines: &[String], room: usize, json: bool, from_end: bool) -> &[String] {
    let size = |line: &String| {
        if json {
            string(line).len() + 1
        } else {
            line.len() + 1
        }
    };
    let ordered: Box<dyn Iterator<Item = &String>> = if from_end {
        Box::new(lines.iter().rev())
    } else {
        Box::new(lines.iter())
    };
    let (mut used, mut kept) = (0, 0);
    for line in ordered {
        used += size(line);
        if used > room {
            break;
        }
        kept += 1;
    }
    if from_end {
        &lines[lines.len() - kept..]
    } else {
        &lines[..kept]
    }
}

/// Последние строки журнала, ужатые до поля digest, в пределах `room` байт ответа
/// (в JSON — с кавычками): причина провала, о котором digest сказать нечего.
/// Возвращает число отброшенных ранних строк и оставшиеся.
pub(super) fn tail_within(text: &str, room: usize, json: bool) -> (usize, Vec<String>) {
    let all: Vec<String> = context_lines(text).into_iter().map(squeeze).collect();
    let kept = fitting(&all, room, json, true).to_vec();
    (all.len() - kept.len(), kept)
}

/// Последние непустые строки журнала, кроме строк-объектов JSON cargo.
fn context_lines(text: &str) -> Vec<&str> {
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with("{\"reason\":"))
        .collect();
    lines[lines.len().saturating_sub(CONTEXT_LINES)..].to_vec()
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
