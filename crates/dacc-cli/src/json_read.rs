//! Минимальное чтение JSON для вывода `cargo metadata` (работа
//! w-workspace-snapshot). Остальной инструмент JSON только пишет; новых
//! зависимостей нет (решение 14), поэтому читатель свой и строгий.
//!
//! Принимается грамматика RFC 8259: объекты, массивы, строки с escape-
//! последовательностями (включая `\uXXXX` и суррогатные пары), числа,
//! `true`, `false`, `null`. Всё прочее — отказ с позицией в байтах: хвост после
//! значения, запятая перед закрывающей скобкой, управляющий знак в строке,
//! число с ведущим нулём, одинокий суррогат, вложенность глубже [`MAX_DEPTH`].

/// Предел вложенности: разбор рекурсивен, и глубокий ввод не должен
/// переполнять стек.
///
/// Почему 1024. Читатель разбирает и строки-сообщения cargo для digest, а в
/// JSON rustc каждая ступень раскрытия макроса — два уровня (`expansion`, затем
/// `span`). Глубину задаёт цепочка РАЗНЫХ макросов: рекурсию одного макроса с
/// тем же местом вызова rustc сворачивает (600 ступеней дают глубину 12), и с
/// `recursion_limit` глубина не связана. Замер на rustc 1.98 nightly: цепочка из
/// 200 разных макросов — глубина 408, из 520 — 1048. Предел 64 молча выбросил бы
/// сообщение из такой цепочки, 1024 покрывает цепочку примерно до 500 макросов; строка
/// глубже не пропадает молча, а становится ошибкой digest. О стеке доказано
/// только то, что показывает тест
/// `a_line_beyond_the_limit_is_refused_without_overflow`: вход на 4096 уровней
/// отвергается по пределу, а не переполнением стека потока на 2 МБ, и 1024
/// уровня в нём разбираются.
pub(crate) const MAX_DEPTH: usize = 1024;

/// Слова отказов, по которым вызывающий отличает класс: вход кончился, пока значению нужно было
/// продолжение, и вложенность глубже [`MAX_DEPTH`]. Любой другой отказ — не JSON.
pub(crate) const CUT: &str = "unexpected end of input";
pub(crate) const TOO_DEEP: &str = "nesting is too deep";

/// Значение JSON. Число хранится текстом: снимку нужны имена и пути, а не
/// арифметика, и потери точности быть не должно.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(String),
    Str(String),
    Array(Vec<Value>),
    /// Члены в порядке записи; повтор ключа допустим грамматикой, [`Value::get`]
    /// берёт первый.
    Object(Vec<(String, Value)>),
}

impl Value {
    /// Член объекта по ключу; у не-объекта — `None`.
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Object(members) => members.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::Str(_) | Value::Array(_) => {
                None
            }
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(text) => Some(text),
            Value::Null
            | Value::Bool(_)
            | Value::Number(_)
            | Value::Array(_)
            | Value::Object(_) => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Value]> {
        match self {
            Value::Array(items) => Some(items),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::Str(_) | Value::Object(_) => {
                None
            }
        }
    }

    /// Неотрицательное целое: число без знака, дроби и порядка; иначе `None`.
    pub fn as_usize(&self) -> Option<usize> {
        let Value::Number(text) = self else {
            return None;
        };
        text.parse().ok()
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }
}

/// Разбирает весь текст как одно значение JSON.
pub fn parse(text: &str) -> Result<Value, String> {
    match parse_prefix(text)? {
        (value, "") => Ok(value),
        (_, rest) => Err(format!(
            "invalid JSON at byte {}: trailing characters after the value",
            text.len() - rest.len()
        )),
    }
}

/// Разбирает одно значение JSON в начале текста (пробелы перед ним пропущены) и возвращает его
/// с остатком текста: пробелы после значения сняты, и остаток начинается со следующего
/// документа или пуст. Так читается вывод, где документы идут подряд (`cargo dupes`).
pub fn parse_prefix(text: &str) -> Result<(Value, &str), String> {
    let mut reader = Reader {
        bytes: text.as_bytes(),
        at: 0,
    };
    reader.skip_space();
    let value = reader.value(0)?;
    reader.skip_space();
    Ok((value, &text[reader.at..]))
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn error(&self, what: &str) -> String {
        if self.at >= self.bytes.len() {
            return format!("invalid JSON at byte {}: {CUT} ({what})", self.at);
        }
        format!("invalid JSON at byte {}: {what}", self.at)
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn skip_space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn expect(&mut self, byte: u8) -> Result<(), String> {
        if self.peek() == Some(byte) {
            self.at += 1;
            Ok(())
        } else {
            Err(self.error(&format!("expected `{}`", char::from(byte))))
        }
    }

    fn literal(&mut self, word: &str, value: Value) -> Result<Value, String> {
        let rest = &self.bytes[self.at..];
        if rest.starts_with(word.as_bytes()) {
            self.at += word.len();
            Ok(value)
        } else {
            // Слово, оборванное концом входа (`tru`), — обрыв, а не чужой текст.
            if word.as_bytes().starts_with(rest) {
                self.at = self.bytes.len();
            }
            Err(self.error("unknown literal"))
        }
    }

    fn value(&mut self, depth: usize) -> Result<Value, String> {
        if depth > MAX_DEPTH {
            return Err(self.error(TOO_DEEP));
        }
        match self.peek() {
            Some(b'{') => self.object(depth),
            Some(b'[') => self.array(depth),
            Some(b'"') => self.string().map(Value::Str),
            Some(b't') => self.literal("true", Value::Bool(true)),
            Some(b'f') => self.literal("false", Value::Bool(false)),
            Some(b'n') => self.literal("null", Value::Null),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(_) => Err(self.error("unexpected character")),
            None => Err(self.error("a value is expected")),
        }
    }

    fn object(&mut self, depth: usize) -> Result<Value, String> {
        self.expect(b'{')?;
        let mut members = Vec::new();
        self.skip_space();
        if self.peek() == Some(b'}') {
            self.at += 1;
            return Ok(Value::Object(members));
        }
        loop {
            self.skip_space();
            if self.peek() != Some(b'"') {
                return Err(self.error("expected a string key"));
            }
            let key = self.string()?;
            self.skip_space();
            self.expect(b':')?;
            self.skip_space();
            members.push((key, self.value(depth + 1)?));
            self.skip_space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b'}') => {
                    self.at += 1;
                    return Ok(Value::Object(members));
                }
                _ => return Err(self.error("expected `,` or `}`")),
            }
        }
    }

    fn array(&mut self, depth: usize) -> Result<Value, String> {
        self.expect(b'[')?;
        let mut items = Vec::new();
        self.skip_space();
        if self.peek() == Some(b']') {
            self.at += 1;
            return Ok(Value::Array(items));
        }
        loop {
            self.skip_space();
            items.push(self.value(depth + 1)?);
            self.skip_space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b']') => {
                    self.at += 1;
                    return Ok(Value::Array(items));
                }
                _ => return Err(self.error("expected `,` or `]`")),
            }
        }
    }

    fn digits(&mut self) -> Result<(), String> {
        let start = self.at;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.at += 1;
        }
        if self.at == start {
            return Err(self.error("expected a digit"));
        }
        Ok(())
    }

    fn number(&mut self) -> Result<Value, String> {
        let start = self.at;
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        if self.peek() == Some(b'0') {
            self.at += 1;
            if matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.error("a number has a leading zero"));
            }
        } else {
            self.digits()?;
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            self.digits()?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            self.digits()?;
        }
        // Срез ASCII-знаков: границы символов соблюдены.
        let text = std::str::from_utf8(&self.bytes[start..self.at])
            .map_err(|_| self.error("a number is not ASCII"))?;
        Ok(Value::Number(text.to_owned()))
    }

    /// Четыре шестнадцатеричные цифры после `\u`.
    fn hex4(&mut self) -> Result<u32, String> {
        let rest = &self.bytes[self.at..];
        let Some(digits) = rest.get(..4) else {
            // Обрыв, только если вход кончился на цифрах; иначе здесь чужой знак.
            if !rest.iter().all(u8::is_ascii_hexdigit) {
                return Err(self.error("a \\u escape needs four hex digits"));
            }
            self.at = self.bytes.len();
            return Err(self.error("a \\u escape is cut short"));
        };
        let mut code = 0u32;
        for &byte in digits {
            let digit = char::from(byte)
                .to_digit(16)
                .ok_or_else(|| self.error("a \\u escape needs four hex digits"))?;
            code = code * 16 + digit;
        }
        self.at += 4;
        Ok(code)
    }

    fn escape(&mut self) -> Result<char, String> {
        let Some(byte) = self.peek() else {
            return Err(self.error("a string is cut short"));
        };
        self.at += 1;
        Ok(match byte {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => {
                let first = self.hex4()?;
                match first {
                    0xD800..=0xDBFF => {
                        if !self.bytes[self.at..].starts_with(b"\\u") {
                            return Err(self.error("a lone high surrogate"));
                        }
                        self.at += 2;
                        let second = self.hex4()?;
                        if !(0xDC00..=0xDFFF).contains(&second) {
                            return Err(self.error("a high surrogate without a low one"));
                        }
                        let code = 0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00);
                        char::from_u32(code).ok_or_else(|| self.error("a bad code point"))?
                    }
                    0xDC00..=0xDFFF => return Err(self.error("a lone low surrogate")),
                    _ => char::from_u32(first).ok_or_else(|| self.error("a bad code point"))?,
                }
            }
            _ => return Err(self.error("unknown escape")),
        })
    }

    fn string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            let start = self.at;
            while !matches!(self.peek(), Some(b'"' | b'\\') | None) {
                if self.bytes[self.at] < 0x20 {
                    return Err(self.error("a control character in a string"));
                }
                self.at += 1;
            }
            // Вход — `&str`, а границы среза стоят на ASCII-знаках.
            out.push_str(
                std::str::from_utf8(&self.bytes[start..self.at])
                    .map_err(|_| self.error("a string is not UTF-8"))?,
            );
            match self.peek() {
                Some(b'"') => {
                    self.at += 1;
                    return Ok(out);
                }
                Some(_) => {
                    self.at += 1;
                    out.push(self.escape()?);
                }
                None => return Err(self.error("a string is not closed")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_kind_of_value() {
        let value =
            parse(" {\"a\": [1, -2.5e+3, true, false, null], \"b\": {\"c\": \"x\"}, \"d\": []} ")
                .expect("разбор");
        let a = value.get("a").and_then(Value::as_array).expect("массив");
        assert_eq!(a[0], Value::Number("1".to_owned()));
        assert_eq!(a[1], Value::Number("-2.5e+3".to_owned()));
        assert_eq!(a[2], Value::Bool(true));
        assert_eq!(a[3], Value::Bool(false));
        assert!(a[4].is_null());
        assert_eq!(
            value
                .get("b")
                .and_then(|b| b.get("c"))
                .and_then(Value::as_str),
            Some("x")
        );
        assert_eq!(value.get("d"), Some(&Value::Array(Vec::new())));
        assert_eq!(value.get("missing"), None);
    }

    #[test]
    fn decodes_escapes_and_multibyte_text() {
        let value =
            parse(r#""q\" b\\ s\/ \n\t\r\b\f \u0041 \u00e9 \ud83d\ude00 — я""#).expect("разбор");
        assert_eq!(
            value.as_str(),
            Some("q\" b\\ s/ \n\t\r\u{8}\u{c} A é \u{1F600} — я")
        );
    }

    #[test]
    fn rejects_malformed_input() {
        for bad in [
            "",
            "   ",
            "{",
            "}",
            "[1,]",
            "[1 2]",
            "{\"a\":1,}",
            "{\"a\" 1}",
            "{a:1}",
            "{\"a\":}",
            "[1] x",
            "nul",
            "truee",
            "01",
            "-",
            "1.",
            ".5",
            "1e",
            "+1",
            "\"abc",
            "\"a\nb\"",
            "\"\\x\"",
            "\"\\u12\"",
            "\"\\u12g4\"",
            "\"\\ud800\"",
            "\"\\ud800\\u0041\"",
            "\"\\udc00\"",
            "'a'",
        ] {
            assert!(parse(bad).is_err(), "принят: {bad:?}");
        }
    }

    #[test]
    fn refuses_nesting_beyond_the_limit() {
        let deep = format!("{}{}", "[".repeat(MAX_DEPTH + 2), "]".repeat(MAX_DEPTH + 2));
        parse(&deep).expect_err("глубина выше предела принята");
        let fine = format!("{}{}", "[".repeat(MAX_DEPTH), "]".repeat(MAX_DEPTH));
        parse(&fine).expect("ровно предельная глубина отвергнута");
    }

    #[test]
    fn a_line_beyond_the_limit_is_refused_without_overflow() {
        // Стек теста — 2 МБ: отказ приходит по пределу, а не по переполнению.
        let deep = format!("{}{}", "[".repeat(MAX_DEPTH * 4), "]".repeat(MAX_DEPTH * 4));
        parse(&deep).expect_err("глубокий массив принят");
        let deep_objects = format!(
            "{}1{}",
            "{\"a\":".repeat(MAX_DEPTH + 2),
            "}".repeat(MAX_DEPTH + 2)
        );
        parse(&deep_objects).expect_err("глубокие объекты приняты");
        let fine = format!("{}{}", "[".repeat(MAX_DEPTH), "]".repeat(MAX_DEPTH));
        parse(&fine).expect("ровно предельная глубина отвергнута");
    }

    #[test]
    fn the_first_of_repeated_keys_wins() {
        let value = parse("{\"k\": 1, \"k\": 2}").expect("разбор");
        assert_eq!(value.get("k"), Some(&Value::Number("1".to_owned())));
    }

    #[test]
    fn only_an_unsigned_integer_reads_as_a_count() {
        let read = |text: &str| parse(text).expect("разбор").as_usize();
        assert_eq!(read("18"), Some(18));
        assert_eq!(read(&usize::MAX.to_string()), Some(usize::MAX));
        // Больше `usize::MAX` — не счётчик, а не обрезанное число.
        let above = format!("{}0", usize::MAX);
        assert_eq!(read(&above), None, "{above}");
        for other in ["-1", "1.5", "1e2", "\"1\"", "null", "[1]"] {
            assert_eq!(read(other), None, "{other}");
        }
    }

    #[test]
    fn a_prefix_gives_the_value_and_the_rest_after_its_whitespace() {
        let (first, rest) = parse_prefix(" {\"a\": 1}\n\n[2] tail").expect("первый документ");
        assert_eq!(first.get("a"), Some(&Value::Number("1".to_owned())));
        assert_eq!(rest, "[2] tail");
        let (second, rest) = parse_prefix(rest).expect("второй документ");
        assert_eq!(second, Value::Array(vec![Value::Number("2".to_owned())]));
        assert_eq!(rest, "tail");
        assert_eq!(parse_prefix("null \n").expect("один"), (Value::Null, ""));
    }

    #[test]
    fn a_prefix_of_broken_text_is_refused_and_parse_names_the_trailing_byte() {
        parse_prefix("  ").expect_err("пусто");
        parse_prefix("[1,").expect_err("оборвано");
        assert_eq!(
            parse("[1] x").expect_err("хвост"),
            "invalid JSON at byte 4: trailing characters after the value"
        );
    }
}
