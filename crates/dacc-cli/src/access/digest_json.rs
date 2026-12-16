//! Строка-сообщение cargo (решение 71): разбор общим читателем `json_read`, без
//! внешних зависимостей (решения 13 и 14). Хвост после значения или разрыв
//! посреди строки — не ошибка разбора, а «не сообщение cargo»: ридер судит
//! строку, а не падает.

use super::digest_parse::Digest;
use super::digest_text::{strip_ansi, strip_head, Span};
use crate::json_read::{self, Value};

/// Строка-объект cargo как значение JSON; хвост после значения или разрыв — не сообщение
/// cargo, а `None`: ридер судит строку, а не падает.
pub(super) fn parse_line(line: &str) -> Option<Value> {
    json_read::parse(line).ok()
}

/// Строка в форме сообщения cargo: объект, чьё первое поле — `reason` (cargo
/// пишет его первым). Нужна, чтобы отвергнутая читателем строка не пропадала
/// молча (см. границу в документации `digest_parse`).
pub(super) fn is_cargo_shaped(line: &str) -> bool {
    line.starts_with("{\"reason\":")
}

/// Число-неотрицательное целое поля (`line_start` и подобные).
fn number(value: &Value) -> Option<usize> {
    match value {
        Value::Number(text) => text.parse().ok(),
        Value::Null | Value::Bool(_) | Value::Str(_) | Value::Array(_) | Value::Object(_) => None,
    }
}

/// Разбор строки-объекта cargo в digest: сообщение компилятора, `build-finished`
/// либо свёрнутый артефакт.
impl Digest {
    /// Строка в форме сообщения cargo, которую читатель отверг: ошибка с местом
    /// `<файл>:номер:1` (объект начинается с первого столбца), а не молчаливая
    /// чистота. Имя файла делает места разных журналов каталога различными.
    pub(super) fn unreadable_line(&mut self, name: &str, number: usize) {
        self.understood = true;
        let head = format!(
            "unreadable cargo JSON line (deeper than {} levels, cut or not JSON): its message is lost",
            json_read::MAX_DEPTH
        );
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
                    span.get("line_start").and_then(number).unwrap_or_default(),
                    span.get("column_start")
                        .and_then(number)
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
        .filter(|line| line.starts_with('{'))
        .filter_map(parse_line)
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
    fn a_cargo_line_parses_and_tails_do_not() {
        let line = r#"{"reason":"compiler-message","message":{"level":"error"}}"#;
        assert!(parse_line(line).is_some());
        assert!(parse_line(&format!("{line} trailing")).is_none());
        assert!(parse_line("{broken").is_none());
        assert!(parse_line("not json").is_none());
    }

    #[test]
    fn fields_of_every_kind_are_read() {
        let value = parse_line(r#"{"s":"текст","n":18,"t":true,"f":false,"z":null,"a":[{"i":1}]}"#)
            .unwrap();
        assert_eq!(value.get("s").and_then(Value::as_str), Some("текст"));
        assert_eq!(value.get("n").and_then(number), Some(18));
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
        let value = parse_line(r#"{"r":"a\nb\tc\"d\\e"}"#).unwrap();
        assert_eq!(
            value.get("r").and_then(Value::as_str),
            Some("a\nb\tc\"d\\e")
        );
        // Сырые UTF-8 байты проходят как есть; \uXXXX разбирается в символ.
        let raw = parse_line("{\"u\":\"é\"}").unwrap();
        assert_eq!(raw.get("u").and_then(Value::as_str), Some("é"));
        let decoded = parse_line(r#"{"u":"\u00e9 \u001b"}"#).unwrap();
        assert_eq!(decoded.get("u").and_then(Value::as_str), Some("é \u{1b}"));
        // Суррогатная пара собирается в символ; одиночная половина и обрыв посреди \u —
        // не сообщение, а не паника.
        let pair = parse_line(r#"{"u":"\ud83d\ude00"}"#).unwrap();
        assert_eq!(pair.get("u").and_then(Value::as_str), Some("\u{1f600}"));
        assert!(parse_line(r#"{"u":"\ud83d"}"#).is_none());
        assert!(parse_line(r#"{"u":"\u00"}"#).is_none());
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
        assert!(parse_line(&line).is_none());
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
