//! Минимальный разбор JSON для строки-сообщения cargo (решение 71): без
//! внешних зависимостей (решения 13 и 14), в духе `json.rs` слоя доступа —
//! объекты, массивы, строки с основными экранированиями, числа и литералы.
//! Хвост после значения или разрыв посреди строки — не ошибка разбора, а
//! «не сообщение cargo»: ридер судит строку, а не падает.

use super::digest_parse::Digest;
use super::digest_text::{strip_ansi, strip_head};

/// Значение JSON: ровно столько, сколько нужно сообщению cargo.
#[derive(Debug)]
pub(super) enum Value {
    Str(String),
    Num(String),
    Bool(bool),
    Null,
    Arr(Vec<Value>),
    Obj(Vec<(String, Value)>),
}

impl Value {
    /// Разбор строки-объекта cargo; хвост или разрыв — не сообщение cargo.
    pub(super) fn parse(line: &str) -> Option<Value> {
        let mut reader = Reader {
            bytes: line.as_bytes(),
            at: 0,
        };
        let value = reader.value()?;
        reader.skip_space();
        (reader.at == reader.bytes.len()).then_some(value)
    }

    pub(super) fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Obj(fields) => fields
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    pub(super) fn text(&self) -> Option<&str> {
        match self {
            Value::Str(text) => Some(text),
            _ => None,
        }
    }

    pub(super) fn number(&self) -> Option<usize> {
        match self {
            Value::Num(text) => text.parse().ok(),
            _ => None,
        }
    }

    pub(super) fn list(&self) -> Option<&[Value]> {
        match self {
            Value::Arr(items) => Some(items),
            _ => None,
        }
    }

    pub(super) fn is_text(&self) -> bool {
        matches!(self, Value::Str(_))
    }

    pub(super) fn is_true(&self) -> bool {
        matches!(self, Value::Bool(true))
    }

    pub(super) fn is_false(&self) -> bool {
        matches!(self, Value::Bool(false))
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn skip_space(&mut self) {
        while matches!(self.bytes.get(self.at), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.at += 1;
        }
    }

    fn value(&mut self) -> Option<Value> {
        self.skip_space();
        match *self.bytes.get(self.at)? {
            b'{' => self.object(),
            b'[' => self.array(),
            b'"' => self.string().map(Value::Str),
            b't' => self.literal("true").map(|()| Value::Bool(true)),
            b'f' => self.literal("false").map(|()| Value::Bool(false)),
            b'n' => self.literal("null").map(|()| Value::Null),
            first if first == b'-' || first.is_ascii_digit() => self.number(),
            _ => None,
        }
    }

    fn literal(&mut self, word: &str) -> Option<()> {
        let end = self.at + word.len();
        if !self.bytes.get(self.at..end)?.eq(word.as_bytes()) {
            return None;
        }
        self.at = end;
        Some(())
    }

    fn number(&mut self) -> Option<Value> {
        let start = self.at;
        while self.bytes.get(self.at).is_some_and(|byte| {
            byte.is_ascii_digit() || matches!(byte, b'-' | b'+' | b'.' | b'e' | b'E')
        }) {
            self.at += 1;
        }
        (self.at > start)
            .then(|| Value::Num(String::from_utf8_lossy(&self.bytes[start..self.at]).into_owned()))
    }

    fn array(&mut self) -> Option<Value> {
        self.at += 1;
        let mut items = Vec::new();
        loop {
            self.skip_space();
            if self.bytes.get(self.at) == Some(&b']') {
                self.at += 1;
                return Some(Value::Arr(items));
            }
            items.push(self.value()?);
            self.skip_space();
            match self.bytes.get(self.at) {
                Some(&b',') => self.at += 1,
                Some(&b']') => {}
                _ => return None,
            }
        }
    }

    fn object(&mut self) -> Option<Value> {
        self.at += 1;
        let mut fields = Vec::new();
        loop {
            self.skip_space();
            if self.bytes.get(self.at) == Some(&b'}') {
                self.at += 1;
                return Some(Value::Obj(fields));
            }
            let name = self.string()?;
            self.skip_space();
            if self.bytes.get(self.at) != Some(&b':') {
                return None;
            }
            self.at += 1;
            fields.push((name, self.value()?));
            self.skip_space();
            match self.bytes.get(self.at) {
                Some(&b',') => self.at += 1,
                Some(&b'}') => {}
                _ => return None,
            }
        }
    }

    /// Строка с основными экранированиями; `\uXXXX` ужимается в «?».
    fn string(&mut self) -> Option<String> {
        if self.bytes.get(self.at) != Some(&b'"') {
            return None;
        }
        self.at += 1;
        let mut out = String::new();
        loop {
            match *self.bytes.get(self.at)? {
                b'"' => {
                    self.at += 1;
                    return Some(out);
                }
                b'\\' => {
                    self.at += 1;
                    match *self.bytes.get(self.at)? {
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        b'r' => out.push('\r'),
                        b'"' | b'\\' | b'/' => out.push(self.bytes[self.at] as char),
                        b'u' => {
                            // \uXXXX: четыре шестнадцатеричные цифры; одиночная
                            // половина суррогатной пары — U+FFFD.
                            let digits = self.bytes.get(self.at + 1..self.at + 5)?;
                            let code =
                                u32::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok()?;
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                            self.at += 4;
                        }
                        _ => return None,
                    }
                    self.at += 1;
                }
                _ => {
                    let start = self.at;
                    while !matches!(self.bytes.get(self.at), None | Some(b'"' | b'\\')) {
                        self.at += 1;
                    }
                    out.push_str(&String::from_utf8_lossy(&self.bytes[start..self.at]));
                }
            }
        }
    }
}

/// Разбор строки-объекта cargo в digest: сообщение компилятора, `build-finished`
/// либо свёрнутый артефакт.
impl Digest {
    /// Строка-объект cargo: сообщение компилятора либо свёрнутый артефакт.
    pub(super) fn cargo_line(&mut self, value: &Value) {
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
            // «build-finished» с success:false — сборка упала, даже если её
            // ошибка ушла в stderr (build.rs, линковка): производная, как и
            // итог cargo, — сворачивается при корне, без него сама провал.
            if reason == "build-finished" && value.get("success").is_some_and(Value::is_false) {
                let head = "the build failed (build-finished success:false)";
                self.fold(true, None, String::new(), 0, 0, head);
                return;
            }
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
            .map(|head| strip_head(&strip_ansi(head)))
            .unwrap_or_default();
        match level {
            "error" => self.fold(true, code, file, line, column, &head),
            "warning" => self.fold(false, code, file, line, column, &head),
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
        .filter_map(Value::parse)
        .filter(|value| value.get("reason").and_then(Value::text) == Some("compiler-message"))
        .filter_map(|value| {
            let message = value.get("message")?;
            let is_error = message.get("level").and_then(Value::text) == Some("error");
            let no_span = message
                .get("spans")
                .and_then(Value::list)
                .is_some_and(<[Value]>::is_empty);
            let rendered = message.get("rendered").and_then(Value::text)?;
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
        assert!(Value::parse(line).is_some());
        assert!(Value::parse(&format!("{line} trailing")).is_none());
        assert!(Value::parse("{broken").is_none());
        assert!(Value::parse("not json").is_none());
    }

    #[test]
    fn fields_of_every_kind_are_read() {
        let value =
            Value::parse(r#"{"s":"текст","n":18,"t":true,"f":false,"z":null,"a":[{"i":1}]}"#)
                .unwrap();
        assert_eq!(value.get("s").and_then(Value::text), Some("текст"));
        assert_eq!(value.get("n").and_then(Value::number), Some(18));
        assert!(value.get("t").is_some_and(Value::is_true));
        assert!(!value.get("f").is_some_and(Value::is_true));
        assert!(value.get("z").is_some());
        assert_eq!(
            value.get("a").and_then(Value::list).map(<[Value]>::len),
            Some(1)
        );
        assert!(value.get("missing").is_none());
    }

    #[test]
    fn escapes_are_unwrapped_and_unicode_is_decoded() {
        let value = Value::parse(r#"{"r":"a\nb\tc\"d\\e"}"#).unwrap();
        assert_eq!(value.get("r").and_then(Value::text), Some("a\nb\tc\"d\\e"));
        // Сырые UTF-8 байты проходят как есть; \uXXXX разбирается в символ.
        let raw = Value::parse("{\"u\":\"é\"}").unwrap();
        assert_eq!(raw.get("u").and_then(Value::text), Some("é"));
        let decoded = Value::parse(r#"{"u":"\u00e9 \u001b"}"#).unwrap();
        assert_eq!(decoded.get("u").and_then(Value::text), Some("é \u{1b}"));
        // Одиночная половина суррогатной пары — U+FFFD; обрыв посреди \u — не
        // сообщение, а не паника.
        let lone = Value::parse(r#"{"u":"\ud83d"}"#).unwrap();
        assert_eq!(lone.get("u").and_then(Value::text), Some("\u{fffd}"));
        assert!(Value::parse(r#"{"u":"\u00"}"#).is_none());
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
}
