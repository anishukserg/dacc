//! Разбор журнала диагностики для `cargo dacc digest` (решение 71): ридер
//! читает существующие журналы и ничего не запускает. Журнал cargo с
//! `--message-format=json` — смешанный поток: строки-объекты cargo
//! (compiler-message, compiler-artifact, build-finished) вперемешку с сырым
//! выводом libtest («test … ok», блоки «---- имя stdout ----», «test
//! result:»). Журнал без JSON — лог шага калитки или CI-лог — несёт те же
//! заголовки error[/warning: и блоки libtest строками. Оба режима дают один
//! [`Digest`] одним проходом.
//!
//! Границы названы, а не скрыты: строка, начинающаяся с «{», считается
//! сообщением cargo, только если разбирается как объект JSON с полем
//! `reason` — тест, печатающий JSON в свой stdout, от сообщения cargo
//! неотличим; сырой текст судится по строкам, и строка вывода теста,
//! начинающаяся с «error[», разбирается как заголовок ошибки.

use super::digest_json::Value;
use super::digest_text::{
    count_after, derivative, head_of, panic_place, span_of, squeeze, strip_head, strip_time,
    test_line,
};

/// Итог разбора журналов: различное — по одному, повторы — счётчиком.
#[derive(Default, Debug)]
pub(crate) struct Digest {
    /// Различные сообщения ошибки: код, главный спан, заголовок, повторы.
    pub(crate) errors: Vec<Msg>,
    /// Предупреждения тем же строем.
    pub(crate) warnings: Vec<Msg>,
    /// Упавшие тесты: имя, место паники и суть.
    pub(crate) failed: Vec<Fail>,
    /// Прошедшие тесты — счётчиком.
    pub(crate) passed: usize,
    /// Игнорированные тесты — счётчиком.
    pub(crate) ignored: usize,
    /// Строки, свёрнутые прочей: заметки, артефакты, хвосты блоков, имена.
    pub(crate) suppressed: usize,
    /// Всего строк журнала.
    pub(crate) lines: usize,
    /// Хоть одна структура распознана: без неё непустой журнал — отказ, а не
    /// чистота (охрана «не понял ничего»).
    pub(crate) understood: bool,
}

/// Различное сообщение компилятора; повторы того же сообщения дают `count`.
#[derive(Debug)]
pub(crate) struct Msg {
    /// Код диагностики (`E0308`); у части сообщений кода нет.
    pub(crate) code: Option<String>,
    /// Главный спан: файл; пусто, когда журнал спана не назвал.
    pub(crate) file: String,
    pub(crate) line: usize,
    pub(crate) column: usize,
    /// Заголовок сообщения без префикса «error[…]»/«warning:».
    pub(crate) head: String,
    /// Сколько раз сообщение повторилось.
    pub(crate) count: usize,
}

/// Упавший тест: имя, место паники и первые строки её сообщения.
#[derive(Debug)]
pub(crate) struct Fail {
    pub(crate) name: String,
    /// `файл:строка:столбец` паники; пусто, когда блока stdout не было.
    pub(crate) place: String,
    /// Первые строки сообщения паники, свёрнутые в одну.
    pub(crate) detail: String,
}

/// Разбор одного журнала: один проход по строкам, JSON и текст в одном цикле.
pub(crate) fn parse(text: &str) -> Digest {
    let mut digest = Digest::default();
    let mut tests = Tests::default();
    // Заголовок ошибки/предупреждения без спана: спан идёт следующей строкой.
    let mut pending: Option<(bool, Option<String>, String)> = None;
    let mut block: Option<Block> = None;
    // Хоть один блок stdout упавшего уже закрыт: только после блоков второе
    // «failures:» открывает сводный список имён, который избыточен — блоки
    // уже назвали каждого — и сворачивается.
    let mut blocks_seen = false;
    let mut naming = false;
    let lines: Vec<&str> = text.lines().collect();
    digest.lines = lines.len();
    let mut at = 0;
    while at < lines.len() {
        // Префикс времени CI (форма GitHub Actions) срезается до разбора:
        // выгруженный журнал несёт его на каждой строке.
        let line = strip_time(lines[at]);
        at += 1;
        // Блок stdout упавшего теста читается до своей границы.
        if let Some(mut open) = block.take() {
            if open.boundary(line) {
                digest.suppressed += open.rest;
                if let Some(fail) = open.finish() {
                    tests.enrich(fail);
                }
                blocks_seen = true;
                // Строка границы судится основным циклом, а не съедается.
                at -= 1;
            } else {
                open.feed(line);
                block = Some(open);
            }
            continue;
        }
        // Сообщение cargo: строка-объект JSON с полем reason.
        if line.starts_with('{') {
            if let Some(value) = Value::parse(line) {
                if value.get("reason").is_some_and(Value::is_text) {
                    digest.cargo_line(&value);
                    continue;
                }
            }
        }
        let trimmed = line.trim();
        // Заголовок ошибки или предупреждения; прежний заголовок без спана
        // сворачивается прежде, чем новый займёт его место.
        if let Some((is_error, code, head)) = head_of(trimmed) {
            digest.understood = true;
            if let Some((was_error, was_code, was_head)) = pending.take() {
                digest.fold(was_error, was_code, String::new(), 0, 0, &was_head);
            }
            pending = Some((is_error, code, head));
            continue;
        }
        if let Some((is_error, code, head)) = pending.take() {
            if let Some((file, line_at, column)) = span_of(trimmed) {
                digest.fold(is_error, code, file, line_at, column, &head);
            } else {
                digest.fold(is_error, code, String::new(), 0, 0, &head);
                // Текущая строка — не спан; она судится на следующей итерации.
                at -= 1;
            }
            continue;
        }
        if span_of(trimmed).is_some() {
            // Спан без заголовка перед ним: производная строка.
            digest.understood = true;
            digest.suppressed += 1;
            continue;
        }
        if trimmed == "failures:" {
            digest.understood = true;
            naming = blocks_seen;
            continue;
        }
        if naming {
            if trimmed.starts_with("test result:") {
                // Сводка закрывает список имён и судится ниже, а не съедается.
                naming = false;
            } else {
                if !trimmed.is_empty() {
                    digest.suppressed += 1;
                }
                continue;
            }
        }
        if let Some(name) = trimmed
            .strip_prefix("---- ")
            .and_then(|rest| rest.strip_suffix(" stdout ----"))
        {
            digest.understood = true;
            block = Some(Block::new(name));
            continue;
        }
        if trimmed.starts_with("test result:") {
            digest.understood = true;
            tests.result(trimmed);
            continue;
        }
        if let Some((name, state)) = test_line(trimmed) {
            digest.understood = true;
            match state {
                "ok" => tests.passed_by_line += 1,
                "FAILED" => tests.failed.push(Fail {
                    name,
                    place: String::new(),
                    detail: String::new(),
                }),
                _ => tests.ignored_by_line += 1,
            }
            continue;
        }
        if !trimmed.is_empty() {
            digest.suppressed += 1;
        }
    }
    if let Some(open) = block {
        digest.suppressed += open.rest;
        if let Some(fail) = open.finish() {
            tests.enrich(fail);
        }
    }
    if let Some((is_error, code, head)) = pending {
        digest.fold(is_error, code, String::new(), 0, 0, &head);
    }
    tests.into_digest(&mut digest);
    digest
}

impl Digest {
    /// Вбирает другой журнал: различное сворачивается, счётчики суммируются.
    /// Для режима каталога — несколько журналов одного прогона.
    pub(crate) fn absorb(&mut self, other: Digest) {
        for msg in other.errors {
            for _ in 0..msg.count {
                self.fold(
                    true,
                    msg.code.clone(),
                    msg.file.clone(),
                    msg.line,
                    msg.column,
                    &msg.head,
                );
            }
        }
        for msg in other.warnings {
            for _ in 0..msg.count {
                self.fold(
                    false,
                    msg.code.clone(),
                    msg.file.clone(),
                    msg.line,
                    msg.column,
                    &msg.head,
                );
            }
        }
        self.failed.extend(other.failed);
        self.passed += other.passed;
        self.ignored += other.ignored;
        self.suppressed += other.suppressed;
        self.lines += other.lines;
        self.understood |= other.understood;
    }

    /// Строка-объект cargo: сообщение компилятора либо свёрнутый артефакт.
    fn cargo_line(&mut self, value: &Value) {
        // Строка-объект cargo с полем reason — распознанная структура, даже
        // артефакт или build-finished: журнал понят, ошибок просто нет.
        self.understood = true;
        let reason = value
            .get("reason")
            .and_then(Value::text)
            .unwrap_or_default();
        let Some(message) = (reason == "compiler-message")
            .then(|| value.get("message"))
            .flatten()
        else {
            self.suppressed += 1;
            return;
        };
        let level = message
            .get("level")
            .and_then(Value::text)
            .unwrap_or_default();
        let code = message
            .get("code")
            .and_then(|code| code.get("code"))
            .and_then(Value::text)
            .filter(|code| !code.is_empty())
            .map(str::to_owned);
        let (file, line, column) = message
            .get("spans")
            .and_then(Value::list)
            .and_then(|spans| {
                spans
                    .iter()
                    .find(|span| span.get("is_primary").is_some_and(Value::is_true))
                    .or_else(|| spans.first())
            })
            .map(|span| {
                (
                    span.get("file_name")
                        .and_then(Value::text)
                        .unwrap_or_default()
                        .to_owned(),
                    span.get("line_start")
                        .and_then(Value::number)
                        .unwrap_or_default(),
                    span.get("column_start")
                        .and_then(Value::number)
                        .unwrap_or_default(),
                )
            })
            .unwrap_or_default();
        // rendered — заголовок целиком; когда его нет или он пуст, суть берёт
        // поле message (запас в одну строку).
        let head = message
            .get("rendered")
            .and_then(Value::text)
            .and_then(|rendered| rendered.lines().next())
            .filter(|line| !line.trim().is_empty())
            .or_else(|| message.get("message").and_then(Value::text))
            .map(strip_head)
            .unwrap_or_default();
        match level {
            "error" => self.fold(true, code, file, line, column, &head),
            "warning" => self.fold(false, code, file, line, column, &head),
            _ => self.suppressed += 1,
        }
    }

    /// Свёртка повтора: то же сообщение (код, спан, заголовок) — счётчиком.
    fn fold(
        &mut self,
        is_error: bool,
        code: Option<String>,
        file: String,
        line: usize,
        column: usize,
        head: &str,
    ) {
        // Производный заголовок (каскад компилятора, итог cargo) — счётчиком,
        // а не отдельной ошибкой (решение 71: в счёт идут корневые причины).
        if derivative(is_error, &code, &file, head) {
            self.suppressed += 1;
            return;
        }
        let sink = if is_error {
            &mut self.errors
        } else {
            &mut self.warnings
        };
        if let Some(known) = sink.iter_mut().find(|known| {
            known.code == code
                && known.file == file
                && known.line == line
                && known.column == column
                && known.head == head
        }) {
            known.count += 1;
        } else {
            sink.push(Msg {
                code,
                file,
                line,
                column,
                head: head.to_owned(),
                count: 1,
            });
        }
    }
}

/// Сводный счёт тестов: строки libtest, упавшие и их блоки.
#[derive(Default)]
struct Tests {
    /// Счёт по строкам «test … ok/ignored», пока сводки не видели.
    passed_by_line: usize,
    ignored_by_line: usize,
    /// Сводные строки «test result:» виделись: их счёт авторитетнее.
    summary_seen: bool,
    summary: (usize, usize),
    failed: Vec<Fail>,
}

impl Tests {
    /// Блок stdout дополняет упавший тест местом и сутью паники.
    fn enrich(&mut self, fail: Fail) {
        if let Some(known) = self.failed.iter_mut().find(|known| known.name == fail.name) {
            if known.place.is_empty() {
                known.place = fail.place;
                known.detail = fail.detail;
            }
        } else {
            self.failed.push(fail);
        }
    }

    /// `test result: FAILED. 1 passed; 1 failed; 0 ignored; …` — счёт целиком.
    fn result(&mut self, line: &str) {
        self.summary_seen = true;
        self.summary.0 += count_after(line, " passed;");
        self.summary.1 += count_after(line, " ignored;");
    }

    fn into_digest(self, digest: &mut Digest) {
        let (passed, ignored) = if self.summary_seen {
            self.summary
        } else {
            (self.passed_by_line, self.ignored_by_line)
        };
        digest.passed = passed;
        digest.ignored = ignored;
        digest.failed = self.failed;
    }
}

/// Блок «---- имя stdout ----»: копит место и первые строки паники, хвост
/// считает свёрнутым.
struct Block {
    name: String,
    place: String,
    detail: Vec<String>,
    rest: usize,
}

impl Block {
    fn new(name: &str) -> Block {
        Block {
            name: name.to_owned(),
            place: String::new(),
            detail: Vec::new(),
            rest: 0,
        }
    }

    /// Строка границы: следующий заголовок блока, сводка или «failures:».
    fn boundary(&self, line: &str) -> bool {
        let trimmed = line.trim();
        trimmed.starts_with("---- ")
            || trimmed.starts_with("test result:")
            || trimmed == "failures:"
    }

    /// Питает блок строкой; блок закрывается только границей или концом файла.
    fn feed(&mut self, line: &str) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            // Пустая строка внутри блока свёрнута: преамбула harness doctest
            // несёт пустые строки перед строкой паники, блок на них не рвётся.
            self.rest += 1;
            return;
        }
        if let Some(place) = panic_place(trimmed) {
            // Место паники сбрасывает преамбулу, накопленную до неё.
            self.place = place;
            self.detail.clear();
            return;
        }
        // Шаблонная заметка libtest о бэктрейсе — производная строка.
        if trimmed.starts_with("note: run with `RUST_BACKTRACE") {
            self.rest += 1;
            return;
        }
        if self.detail.len() < 3 {
            self.detail.push(squeeze(trimmed));
        } else {
            self.rest += 1;
        }
    }

    fn finish(self) -> Option<Fail> {
        (!self.place.is_empty() || !self.detail.is_empty()).then_some(Fail {
            name: self.name,
            place: self.place,
            detail: self.detail.join(" "),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failing_test_log_folds_into_one_digest() {
        let text = "{\"reason\":\"build-finished\",\"success\":true}\n\
                    \nrunning 2 tests\ntest tests::passes ... ok\ntest tests::boom ... FAILED\n\
                    \nfailures:\n\n---- tests::boom stdout ----\n\
                    thread 'tests::boom' (1) panicked at src/lib.rs:9:5:\nassertion failed\n\
                    note: run with `RUST_BACKTRACE=1`\n\nfailures:\n    tests::boom\n\n\
                    test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out;\n";
        let digest = parse(text);
        assert_eq!(digest.errors.len(), 0);
        assert_eq!(digest.passed, 1);
        assert_eq!(digest.failed.len(), 1);
        assert_eq!(digest.failed[0].name, "tests::boom");
        assert_eq!(digest.failed[0].place, "src/lib.rs:9:5");
        assert_eq!(digest.failed[0].detail, "assertion failed");
        assert!(digest.suppressed >= 2, "{:?}", digest.suppressed);
    }

    #[test]
    fn a_compiler_message_folds_with_its_primary_span() {
        let line = r#"{"reason":"compiler-message","message":{"level":"error","code":{"code":"E0308"},"rendered":"error[E0308]: mismatched types\n --> src/lib.rs:5:18\n","spans":[{"file_name":"src/lib.rs","line_start":5,"column_start":18,"is_primary":true}]}}"#;
        let digest = parse(&format!("{line}\n{line}\n"));
        assert_eq!(digest.errors.len(), 1);
        let error = &digest.errors[0];
        assert_eq!(error.code.as_deref(), Some("E0308"));
        assert_eq!(error.file, "src/lib.rs");
        assert_eq!((error.line, error.column), (5, 18));
        assert_eq!(error.head, "mismatched types");
        assert_eq!(error.count, 2);
    }

    #[test]
    fn a_text_log_head_takes_the_span_that_follows_it() {
        let text =
            "error[E0308]: mismatched types\n --> src/lib.rs:5:18\nwarning: unused variable: x\n";
        let digest = parse(text);
        assert_eq!(digest.errors.len(), 1);
        assert_eq!(digest.errors[0].file, "src/lib.rs");
        assert_eq!(digest.warnings.len(), 1);
        assert_eq!(digest.warnings[0].head, "unused variable: x");
    }

    #[test]
    fn a_test_printing_json_is_not_a_cargo_message() {
        let text = "{\"my\": \"output\"}\ntest t ... ok\n";
        let digest = parse(text);
        assert_eq!(digest.passed, 1);
        assert_eq!(digest.errors.len(), 0);
    }

    #[test]
    fn the_summary_after_the_name_list_is_not_swallowed() {
        // Сводка называет 7 прошедших, а построчно виден один: счёт берётся
        // из сводки — значит, строка «test result:» дошла до счётчика.
        let text = "test t1 ... ok\n\
                    \nfailures:\n\n---- t2 stdout ----\n\
                    thread 't2' (1) panicked at f.rs:1:1:\nboom\n\n\
                    failures:\n    t2\n\n\
                    test result: FAILED. 7 passed; 1 failed; 2 ignored;\n";
        let digest = parse(text);
        assert_eq!(digest.passed, 7);
        assert_eq!(digest.ignored, 2);
        assert_eq!(digest.failed.len(), 1);
    }

    #[test]
    fn a_cascade_head_folds_into_the_suppressed_count() {
        let text = "error[E0308]: mismatched types\n --> src/lib.rs:5:18\n\
                    error: could not compile `dacc` (bin) due to 1 previous error\n";
        let digest = parse(text);
        assert_eq!(digest.errors.len(), 1);
        assert_eq!(digest.errors[0].code.as_deref(), Some("E0308"));
        assert_eq!(digest.errors[0].count, 1);
        assert!(digest.suppressed >= 1, "{:?}", digest.suppressed);
    }

    #[test]
    fn a_doctest_block_keeps_the_panic_place_after_the_harness_preamble() {
        let text = "running 1 test\ntest src/lib.rs - add (line 3) ... FAILED\n\
                    \nfailures:\n\n---- src/lib.rs - add (line 3) stdout ----\n\
                    Test executable failed (exit status: 101).\n\
                    \nthread 'main' panicked at src/lib.rs:5:1:\n\
                    assertion `left == right` failed\n\
                    \nnote: run with `RUST_BACKTRACE=1`\n\nfailures:\n    src/lib.rs - add (line 3)\n\n\
                    test result: FAILED. 0 passed; 1 failed; 0 ignored;\n";
        let digest = parse(text);
        assert_eq!(digest.failed.len(), 1);
        assert_eq!(digest.failed[0].name, "src/lib.rs - add (line 3)");
        assert_eq!(digest.failed[0].place, "src/lib.rs:5:1");
        assert_eq!(digest.failed[0].detail, "assertion `left == right` failed");
    }

    #[test]
    fn a_message_without_rendered_reads_its_message_field() {
        let line = r#"{"reason":"compiler-message","message":{"level":"error","code":{"code":"E0308"},"message":"mismatched types","spans":[{"file_name":"src/lib.rs","line_start":5,"column_start":18,"is_primary":true}]}}"#;
        let digest = parse(&format!("{line}\n"));
        assert_eq!(digest.errors.len(), 1);
        assert_eq!(digest.errors[0].head, "mismatched types");
    }

    #[test]
    fn an_unrecognized_log_is_not_understood() {
        // Диагностика rustc без cargo-обёртки reason: ни JSON с reason, ни
        // заголовок error[…]/warning: — ничего не распознано.
        let text = r#"{"$message_type":"diagnostic","message":"mismatched types","level":"error"}"#;
        let digest = parse(text);
        assert!(!digest.understood);
        assert!(digest.suppressed > 0);
        // Напротив, строка cargo с reason распознана даже без ошибок.
        let cargo = parse("{\"reason\":\"build-finished\",\"success\":true}\n");
        assert!(cargo.understood);
    }
}
