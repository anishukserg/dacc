//! Разбор JSON для сценариев: ровно столько, сколько нужно проверке ответов
//! машинного формата. Внешних зависимостей у инструмента нет (решение 14),
//! поэтому читатель свой; ошибка разбора роняет сценарий с позицией.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 12 мест на 2026-12-15"
)]
#![expect(clippy::excessive_nesting, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 5 мест на 2026-12-15")]
#![expect(clippy::indexing_slicing, reason = "LINT-DEBT: 5 мест на 2026-12-15")]
#![expect(clippy::panic, reason = "LINT-DEBT: 5 мест на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 9 мест на 2026-12-15")]

/// Разобранное значение JSON: ровно столько, сколько нужно сценариям.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(String),
    Text(String),
    List(Vec<Json>),
    /// Поля в порядке записи: порядок полей — часть ответа.
    Object(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> &Json {
        match self {
            Json::Object(fields) => fields
                .iter()
                .find(|(name, _)| name == key)
                .map_or_else(|| panic!("нет поля {key:?} в {self:?}"), |(_, value)| value),
            other @ (Json::Null
            | Json::Bool(_)
            | Json::Number(_)
            | Json::Text(_)
            | Json::List(_)) => {
                panic!("{other:?} не объект")
            }
        }
    }

    pub fn keys(&self) -> Vec<&str> {
        match self {
            Json::Object(fields) => fields.iter().map(|(name, _)| name.as_str()).collect(),
            other @ (Json::Null
            | Json::Bool(_)
            | Json::Number(_)
            | Json::Text(_)
            | Json::List(_)) => {
                panic!("{other:?} не объект")
            }
        }
    }

    pub fn text(&self) -> &str {
        match self {
            Json::Text(text) => text,
            other @ (Json::Null
            | Json::Bool(_)
            | Json::Number(_)
            | Json::List(_)
            | Json::Object(_)) => {
                panic!("{other:?} не строка")
            }
        }
    }

    pub fn list(&self) -> &[Json] {
        match self {
            Json::List(items) => items,
            other @ (Json::Null
            | Json::Bool(_)
            | Json::Number(_)
            | Json::Text(_)
            | Json::Object(_)) => {
                panic!("{other:?} не массив")
            }
        }
    }

    /// Значение `null`.
    pub fn is_null(&self) -> bool {
        *self == Json::Null
    }

    /// Булев флаг: `true` только у `Bool(true)`.
    pub fn flag(&self) -> bool {
        matches!(self, Json::Bool(true))
    }

    /// Неотрицательное целое поля-числа.
    pub fn number(&self) -> Option<usize> {
        match self {
            Json::Number(text) => text.parse().ok(),
            Json::Null | Json::Bool(_) | Json::Text(_) | Json::List(_) | Json::Object(_) => None,
        }
    }

    /// Строки массива объектов по ключу.
    pub fn column(&self, key: &str) -> Vec<&str> {
        self.list()
            .iter()
            .map(|item| item.get(key).text())
            .collect()
    }
}

/// Разбор одного значения JSON; хвост после значения — провал сценария.
pub fn parse(text: &str) -> Json {
    let mut reader = Reader {
        bytes: text.trim().as_bytes(),
        at: 0,
    };
    let value = reader.value();
    assert_eq!(
        reader.at,
        reader.bytes.len(),
        "хвост после значения: {text}"
    );
    value
}

/// Разбор с контекстом: сбой разбора роняет сценарий причиной, разбираемым
/// текстом и `context` (например, всем выводом команды).
pub fn parse_or_show(text: &str, context: &str) -> Json {
    std::panic::catch_unwind(|| parse(text)).unwrap_or_else(|payload| {
        let problem = payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied())
            .unwrap_or("?");
        panic!("не JSON ({problem}): {text:?}\n{context}")
    })
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn skip(&mut self) {
        while self.bytes.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
    }

    fn expect(&mut self, byte: u8) {
        self.skip();
        assert_eq!(
            self.bytes.get(self.at),
            Some(&byte),
            "ждали {}",
            char::from(byte)
        );
        self.at += 1;
    }

    fn eat(&mut self, byte: u8) -> bool {
        self.skip();
        let hit = self.bytes.get(self.at) == Some(&byte);
        self.at += usize::from(hit);
        hit
    }

    fn word(&mut self, word: &str, value: Json) -> Json {
        assert!(
            self.bytes[self.at..].starts_with(word.as_bytes()),
            "ждали {word}"
        );
        self.at += word.len();
        value
    }

    fn value(&mut self) -> Json {
        self.skip();
        match self.bytes.get(self.at).copied().expect("конец ввода") {
            b'{' => {
                self.at += 1;
                let mut fields = Vec::new();
                while !self.eat(b'}') {
                    if !fields.is_empty() {
                        self.expect(b',');
                    }
                    self.skip();
                    let name = self.string();
                    self.expect(b':');
                    fields.push((name, self.value()));
                }
                Json::Object(fields)
            }
            b'[' => {
                self.at += 1;
                let mut items = Vec::new();
                while !self.eat(b']') {
                    if !items.is_empty() {
                        self.expect(b',');
                    }
                    items.push(self.value());
                }
                Json::List(items)
            }
            b'"' => Json::Text(self.string()),
            b't' => self.word("true", Json::Bool(true)),
            b'f' => self.word("false", Json::Bool(false)),
            b'n' => self.word("null", Json::Null),
            _ => {
                let start = self.at;
                while self
                    .bytes
                    .get(self.at)
                    .is_some_and(|byte| byte.is_ascii_digit() || *byte == b'-')
                {
                    self.at += 1;
                }
                let number = &self.bytes[start..self.at];
                assert!(!number.is_empty(), "не значение JSON на {start}");
                Json::Number(String::from_utf8_lossy(number).into_owned())
            }
        }
    }

    fn string(&mut self) -> String {
        assert_eq!(self.bytes.get(self.at), Some(&b'"'), "ждали строку");
        self.at += 1;
        let mut out = Vec::new();
        loop {
            let byte = self.bytes[self.at];
            self.at += 1;
            match byte {
                b'"' => return String::from_utf8(out).expect("строка UTF-8"),
                b'\\' => {
                    let escape = self.bytes[self.at];
                    self.at += 1;
                    match escape {
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'u' => {
                            let hex = std::str::from_utf8(&self.bytes[self.at..self.at + 4])
                                .expect("шестнадцатеричные цифры");
                            self.at += 4;
                            let code = u32::from_str_radix(hex, 16).expect("код символа");
                            let c = char::from_u32(code).expect("символ вне суррогатов");
                            out.extend(c.to_string().into_bytes());
                        }
                        other => out.push(other),
                    }
                }
                control if control < 0x20 => {
                    panic!("сырой управляющий символ {control:#04x} в строке JSON")
                }
                other => out.push(other),
            }
        }
    }
}
