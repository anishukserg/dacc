//! Строка-сообщение cargo (решение 71): разбор общим читателем `json_read`, без
//! внешних зависимостей (решения 13 и 14). Хвост после значения не делает строку
//! «не сообщением cargo»: журнал шага nextest — один файл на stdout и stderr, а
//! nextest пишет пересланную строку cargo и её перевод строки двумя записями, и
//! текст stderr (`error`) ложится между ними. Значение с полем `reason` — сообщение
//! cargo, хвост судится как отдельная строка. Разрыв посреди значения — отказ с
//! названным классом: ридер судит строку, а не падает.

use super::digest_parse::Digest;
use super::digest_text::{strip_ansi, strip_head, Span};
use crate::json_read::{self, Value};

/// Почему читатель отверг строку: класс по тексту его отказа, без текста самой строки.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    /// Вход кончился посреди значения: строка обрезана.
    Cut,
    /// Вложенность глубже [`json_read::MAX_DEPTH`] уровней.
    TooDeep,
    /// Не JSON: чужой знак там, где значение продолжается иначе.
    NotJson,
}

/// Строка-объект cargo как значение JSON и хвост после него. Хвост не пуст, когда
/// stderr лёг между строкой и её переводом строки (шапка модуля); судит его вызывающий.
pub(super) fn parse_line(line: &str) -> Result<(Value, &str), Refusal> {
    json_read::parse_prefix(line).map_err(|error| {
        if error.contains(json_read::TOO_DEEP) {
            Refusal::TooDeep
        } else if error.contains(json_read::CUT) {
            Refusal::Cut
        } else {
            Refusal::NotJson
        }
    })
}

/// Строка журнала, разобранная как сообщения cargo подряд: сообщения (значения с полем
/// `reason`), остаток строки после них и отказ читателя, если остаток начинается со значения,
/// которое читатель отверг. Остаток судит вызывающий, как отдельную строку.
pub(super) struct Split<'a> {
    pub(super) messages: Vec<Value>,
    pub(super) rest: &'a str,
    pub(super) refusal: Option<Refusal>,
}

pub(super) fn split_line(line: &str) -> Split<'_> {
    let mut split = Split {
        messages: Vec::new(),
        rest: line,
        refusal: None,
    };
    while split.rest.starts_with('{') {
        match parse_line(split.rest) {
            Ok((value, tail)) if value.get("reason").and_then(Value::as_str).is_some() => {
                split.messages.push(value);
                split.rest = tail;
            }
            Ok(_) => break,
            Err(refusal) => {
                split.refusal = Some(refusal);
                break;
            }
        }
    }
    split
}

/// Строка в форме сообщения cargo: объект, чьё первое поле — `reason` (cargo
/// пишет его первым). Нужна, чтобы отвергнутая читателем строка не пропадала
/// молча (см. границу в документации `digest_parse`).
pub(super) fn is_cargo_shaped(line: &str) -> bool {
    line.starts_with("{\"reason\":")
}

/// Разбор строки-объекта cargo в digest: сообщение компилятора, `build-finished`
/// либо свёрнутый артефакт.
impl Digest {
    /// Строка в форме сообщения cargo, которую читатель отверг: ошибка с местом
    /// `<файл>:номер:1` (объект начинается с первого столбца), а не молчаливая
    /// чистота. Имя файла делает места разных журналов каталога различными.
    pub(super) fn unreadable_line(&mut self, name: &str, number: usize, refusal: Refusal) {
        self.understood = true;
        let why = match refusal {
            Refusal::Cut => "cut inside a value".to_owned(),
            Refusal::TooDeep => format!("nested deeper than {} levels", json_read::MAX_DEPTH),
            Refusal::NotJson => "not valid JSON".to_owned(),
        };
        let head = format!("unreadable cargo JSON line ({why}): its message is lost");
        self.fold(true, None, (name.to_owned(), number, 1), &head);
    }

    /// Строка-объект cargo: сообщение компилятора либо свёрнутый артефакт.
    pub(super) fn cargo_line(&mut self, value: &Value) {
        // Строка-объект cargo с полем reason — распознанная структура, даже
        // артефакт или build-finished: журнал понят, ошибок просто нет.
        self.understood = true;
        let reason = value
            .get("reason")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let Some(message) = (reason == "compiler-message")
            .then(|| value.get("message"))
            .flatten()
        else {
            // «build-finished» с success:false — сборка упала, даже если её
            // ошибка ушла в stderr (build.rs, линковка): производная, как и
            // итог cargo, — сворачивается при корне, без него сама провал.
            if reason == "build-finished"
                && value
                    .get("success")
                    .is_some_and(|flag| *flag == Value::Bool(false))
            {
                let head = "the build failed (build-finished success:false)";
                self.fold(true, None, Span::default(), head);
                return;
            }
            self.suppressed += 1;
            return;
        };
        let level = message
            .get("level")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let code = message
            .get("code")
            .and_then(|code| code.get("code"))
            .and_then(Value::as_str)
            .filter(|code| !code.is_empty())
            .map(str::to_owned);
        let (file, line, column) = message
            .get("spans")
            .and_then(Value::as_array)
            .and_then(|spans| {
                spans
                    .iter()
                    .find(|span| {
                        span.get("is_primary")
                            .is_some_and(|flag| *flag == Value::Bool(true))
                    })
                    .or_else(|| spans.first())
            })
            .map(|span| {
                (
                    span.get("file_name")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    span.get("line_start")
                        .and_then(Value::as_usize)
                        .unwrap_or_default(),
                    span.get("column_start")
                        .and_then(Value::as_usize)
                        .unwrap_or_default(),
                )
            })
            .unwrap_or_default();
        // rendered — заголовок целиком; когда его нет или он пуст, суть берёт
        // поле message (запас в одну строку).
        let head = message
            .get("rendered")
            .and_then(Value::as_str)
            .and_then(|rendered| rendered.lines().next())
            .filter(|line| !line.trim().is_empty())
            .or_else(|| message.get("message").and_then(Value::as_str))
            .map(|head| strip_head(&strip_ansi(head)))
            .unwrap_or_default();
        match level {
            "error" => self.fold(true, code, (file, line, column), &head),
            "warning" => self.fold(false, code, (file, line, column), &head),
            _ => self.suppressed += 1,
        }
    }
}

/// Полный `rendered` ошибок без спана: ошибка линковки, ошибка сборки без
/// исходной строки. Её причина — «= note: …» внутри rendered, а не заголовок,
/// который берёт digest. Только сообщения cargo с level «error» и пустым
/// списком спанов, в порядке появления; цвет ANSI срезан.
pub(super) fn spanless_rendered(text: &str) -> Vec<String> {
    text.lines()
        .flat_map(|line| split_line(line).messages)
        .filter(|value| value.get("reason").and_then(Value::as_str) == Some("compiler-message"))
        .filter_map(|value| {
            let message = value.get("message")?;
            let is_error = message.get("level").and_then(Value::as_str) == Some("error");
            let no_span = message
                .get("spans")
                .and_then(Value::as_array)
                .is_some_and(<[Value]>::is_empty);
            let rendered = message.get("rendered").and_then(Value::as_str)?;
            (is_error && no_span).then(|| strip_ansi(rendered).trim_end().to_owned())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cargo_line_parses_with_its_tail_and_a_refusal_names_its_class() {
        let line = r#"{"reason":"compiler-message","message":{"level":"error"}}"#;
        assert_eq!(parse_line(line).map(|(_, tail)| tail), Ok(""));
        // Хвост — не отказ: значение читается, хвост отдаётся вызывающему.
        let torn = format!("{line}error");
        let (value, tail) = parse_line(&torn).expect("значение с хвостом");
        assert_eq!(
            value.get("reason").and_then(Value::as_str),
            Some("compiler-message")
        );
        assert_eq!(tail, "error");
        // Обрыв посреди значения, любой: строка, объект, число, слово, `\u`.
        for cut in [
            "{\"reason\":\"compi",
            "{\"reason\":1",
            "{\"reason\":",
            "{\"reason\":tru",
            "{\"reason\":\"a\\u12",
            "{\"reason\":[1,",
        ] {
            assert_eq!(parse_line(cut).err(), Some(Refusal::Cut), "{cut}");
        }
        let deep = format!("{}1{}", "[".repeat(1100), "]".repeat(1100));
        assert_eq!(parse_line(&deep).err(), Some(Refusal::TooDeep));
        for other in ["{broken", "{\"reason\":\"a\" \"b\":1}", "{\"reason\":trux}"] {
            assert_eq!(parse_line(other).err(), Some(Refusal::NotJson), "{other}");
        }
    }

    #[test]
    fn a_tail_that_starts_a_cargo_line_is_read_as_a_message_of_its_own() {
        let one = r#"{"reason":"compiler-message","message":{"level":"error","message":"one","spans":[]}}"#;
        let two = r#"{"reason": "compiler-message", "message": {"level": "error", "message": "two", "spans": []}}"#;
        let torn = format!("{one}{two}text after\n");
        let split = split_line(&torn);
        assert_eq!(split.messages.len(), 2);
        assert_eq!((split.rest, split.refusal), ("text after\n", None));
        let digest = crate::access::digest_parse::parse(&format!("{one}{two}error\n"));
        let heads: Vec<_> = digest.errors.iter().map(|msg| msg.head.as_str()).collect();
        assert_eq!(heads, ["one", "two"]);
        // Хвост-текст судится теми же проверками, что строка: заголовок ошибки в нём — ошибка.
        let digest = crate::access::digest_parse::parse(&format!("{one}error: boom\n"));
        let heads: Vec<_> = digest.errors.iter().map(|msg| msg.head.as_str()).collect();
        assert_eq!(heads, ["one", "boom"]);
        // Хвост, который читатель отверг, — отдельная строка в форме cargo: отказ с классом.
        let digest = crate::access::digest_parse::parse(&format!("{one}{{\"reason\":\"cut\n"));
        assert_eq!(digest.errors.len(), 2);
        assert!(
            digest.errors[1].head.contains("cut inside a value"),
            "{:?}",
            digest.errors
        );
    }

    #[test]
    fn the_class_of_a_refused_line_is_in_the_head_without_its_text() {
        let deep = macro_message(520);
        let cases = [
            ("{\"reason\":\"secret", "cut inside a value"),
            ("{\"reason\":\"secret\" \"x\":1}", "not valid JSON"),
            (deep.as_str(), "nested deeper than 1024 levels"),
        ];
        for (line, why) in cases {
            let digest = crate::access::digest_parse::parse(line);
            assert_eq!(digest.errors.len(), 1, "{line}");
            let head = &digest.errors[0].head;
            assert_eq!(
                head,
                &format!("unreadable cargo JSON line ({why}): its message is lost")
            );
            assert!(!head.contains("secret"));
        }
    }

    #[test]
    fn fields_of_every_kind_are_read() {
        let value = parse_line(r#"{"s":"текст","n":18,"t":true,"f":false,"z":null,"a":[{"i":1}]}"#)
            .unwrap()
            .0;
        assert_eq!(value.get("s").and_then(Value::as_str), Some("текст"));
        assert_eq!(value.get("n").and_then(Value::as_usize), Some(18));
        assert!(value
            .get("t")
            .is_some_and(|flag| *flag == Value::Bool(true)));
        assert!(!value
            .get("f")
            .is_some_and(|flag| *flag == Value::Bool(true)));
        assert!(value.get("z").is_some());
        assert_eq!(
            value.get("a").and_then(Value::as_array).map(<[Value]>::len),
            Some(1)
        );
        assert!(value.get("missing").is_none());
    }

    #[test]
    fn escapes_are_unwrapped_and_unicode_is_decoded() {
        let value = parse_line(r#"{"r":"a\nb\tc\"d\\e"}"#).unwrap().0;
        assert_eq!(
            value.get("r").and_then(Value::as_str),
            Some("a\nb\tc\"d\\e")
        );
        // Сырые UTF-8 байты проходят как есть; \uXXXX разбирается в символ.
        let raw = parse_line("{\"u\":\"é\"}").unwrap().0;
        assert_eq!(raw.get("u").and_then(Value::as_str), Some("é"));
        let decoded = parse_line(r#"{"u":"\u00e9 \u001b"}"#).unwrap().0;
        assert_eq!(decoded.get("u").and_then(Value::as_str), Some("é \u{1b}"));
        // Суррогатная пара собирается в символ; одиночная половина и обрыв посреди \u —
        // не сообщение, а не паника.
        let pair = parse_line(r#"{"u":"\ud83d\ude00"}"#).unwrap().0;
        assert_eq!(pair.get("u").and_then(Value::as_str), Some("\u{1f600}"));
        assert_eq!(
            parse_line(r#"{"u":"\ud83d"}"#).err(),
            Some(Refusal::NotJson)
        );
        assert_eq!(parse_line(r#"{"u":"\u00"}"#).err(), Some(Refusal::NotJson));
    }

    #[test]
    fn only_spanless_errors_give_their_rendered_text() {
        let spanless = r#"{"reason":"compiler-message","message":{"level":"error","rendered":"error: linking with `cc` failed\n  = note: ld: cannot find -lx\n","spans":[]}}"#;
        let spanned = r#"{"reason":"compiler-message","message":{"level":"error","rendered":"error[E0308]: x\n","spans":[{"file_name":"a.rs","line_start":1,"column_start":1,"is_primary":true}]}}"#;
        let warning = r#"{"reason":"compiler-message","message":{"level":"warning","rendered":"warning: x\n","spans":[]}}"#;
        let text = format!("{spanned}\n{spanless}\n{warning}\nplain line\n");
        assert_eq!(
            spanless_rendered(&text),
            ["error: linking with `cc` failed\n  = note: ld: cannot find -lx"]
        );
    }

    /// Журнал шага nextest из упавшей калитки: nextest пишет строку JSON cargo и её перевод
    /// строки двумя записями, «error» из stderr cargo легло между ними (не воспроизводится
    /// без гонки, поэтому журнал собран по снятой форме). `torn == false` — тот же журнал без
    /// разрыва: «error» и «: could not compile…» одной строкой, как печатает cargo.
    fn linker_log(torn: bool) -> String {
        let (before, after) = if torn {
            ("error\n", ": could not")
        } else {
            ("\n", "error: could not")
        };
        let message = r#"{"reason": "compiler-message", "package_id": "path+file:///x/probe#0.1.0", "message": {"level": "error", "rendered": "error: linking with `cc` failed: exit status: 1\n  |\n  = note: rust-lld: error: unable to find library -lx\n", "spans": [], "code": null, "children": [], "message": "linking with `cc` failed: exit status: 1"}}"#;
        format!(
            "   Compiling probe v0.1.0 (/x/probe)\n{message}{before}\
             {after} compile `probe` (lib test) due to 1 previous error\n\
             {{\"reason\":\"build-finished\",\"success\":false}}\n\
             error: command `cargo test --no-run` exited with code 101\n"
        )
    }

    #[test]
    fn a_message_torn_by_stderr_keeps_its_head_and_its_rendered_cause() {
        let log = linker_log(true);
        let digest = crate::access::digest_parse::parse(&log);
        assert_eq!(digest.errors.len(), 1, "{:?}", digest.errors);
        let head = &digest.errors[0].head;
        assert!(head.starts_with("linking with `cc` failed"), "{head}");
        // Хвост — часть той же строки: «suppressed» тот же, что у журнала без разрыва.
        let healthy = crate::access::digest::read(&linker_log(false));
        assert_eq!(
            crate::access::digest::read(&log).suppressed,
            healthy.suppressed
        );
        let rendered = spanless_rendered(&log);
        assert_eq!(rendered.len(), 1);
        assert!(
            rendered[0].contains("unable to find library -lx"),
            "{rendered:?}"
        );
        // Раздел «errors without a span» digest печатает, как на целой строке.
        let extras = crate::access::digest::extras(&digest, &log);
        assert!(
            extras.contains("errors without a span, as the compiler rendered them:")
                && extras.contains("unable to find library -lx"),
            "{extras}"
        );
    }

    /// Сообщение cargo с `steps` ступенями раскрытия макроса: каждая — два
    /// уровня JSON (`expansion`, затем `span`), как в выводе rustc.
    fn macro_message(steps: usize) -> String {
        let mut expansion = String::from("null");
        for _ in 0..steps {
            expansion = format!(
                r#"{{"span":{{"file_name":"macro.rs","is_primary":false,"line_start":1,"column_start":1,"expansion":{expansion}}},"macro_decl_name":"m!","def_site_span":null}}"#
            );
        }
        format!(
            r#"{{"reason":"compiler-message","message":{{"level":"error","message":"deep","rendered":"error: deep\n","code":{{"code":"E0425"}},"spans":[{{"file_name":"src/lib.rs","is_primary":true,"line_start":7,"column_start":3,"expansion":{expansion}}}]}}}}"#
        )
    }

    #[test]
    fn a_message_from_a_deep_macro_is_still_a_message() {
        // Цепочка из 130 разных макросов: около 260 уровней JSON, предел не задет.
        let digest = crate::access::digest_parse::parse(&macro_message(130));
        assert_eq!(digest.errors.len(), 1);
        let msg = &digest.errors[0];
        assert_eq!(msg.code.as_deref(), Some("E0425"));
        assert_eq!(
            (msg.file.as_str(), msg.line, msg.column),
            ("src/lib.rs", 7, 3)
        );
        assert_eq!(msg.head, "deep");
    }

    #[test]
    fn a_line_deeper_than_the_limit_is_no_message() {
        // 600 ступеней — около 1200 уровней, глубже предела читателя: сообщением
        // она не читается, но и молча не пропадает.
        let line = macro_message(600);
        assert_eq!(parse_line(&line).err(), Some(Refusal::TooDeep));
        let digest = crate::access::digest_parse::parse(&line);
        assert_eq!(digest.errors.len(), 1);
    }

    #[test]
    fn a_cargo_line_beyond_the_limit_is_an_error_not_silence() {
        // 1048 уровней, как у цепочки из 520 разных макросов, и без build-finished.
        let digest = crate::access::digest_parse::parse(&macro_message(520));
        assert_eq!(digest.errors.len(), 1);
        let msg = &digest.errors[0];
        assert!(
            msg.head.starts_with("unreadable cargo JSON line"),
            "{}",
            msg.head
        );
        assert_eq!((msg.file.as_str(), msg.line), ("<log>", 1));
        // Номер строки — настоящий, а чужой текст рядом читается как прежде.
        let text = format!("note\n{}\n{}\n", macro_message(520), macro_message(520));
        let digest = crate::access::digest_parse::parse(&text);
        assert_eq!(digest.errors.len(), 1);
        assert_eq!(digest.errors[0].count, 2);
        assert_eq!(
            digest.errors[0]
                .spots
                .iter()
                .map(|s| s.line)
                .collect::<Vec<_>>(),
            [2, 3]
        );
    }

    #[test]
    fn a_cut_cargo_line_is_an_error_but_a_brace_text_line_is_not() {
        let cut = &macro_message(2)[..40];
        assert_eq!(crate::access::digest_parse::parse(cut).errors.len(), 1);
        // Тест, печатающий JSON или скобки без `"reason"` в начале, — текст.
        for text in [
            "{\"a\":",
            "{broken",
            "{ \"reason\": 1",
            "{}",
            "{\"type\":\"test\"}",
        ] {
            let digest = crate::access::digest_parse::parse(&format!("{text}\n"));
            assert!(digest.errors.is_empty(), "{text}");
        }
    }
}
