//! Собственный лексер по тексту: ровно столько Rust, сколько нужно, чтобы не путать код со
//! строками и комментариями. Обычная и сырая строка дают токен с телом (значение раскрывает
//! `literal.rs`, решение 70); остальные литералы (байтовые и C-строки, символы, числа) и комментарии
//! токенов с содержимым не дают; комментарии лексер отдаёт отдельным списком [`Comment`] (мера
//! `MarkerNear` ищет в них пометку); ошибка (незакрытая строка или комментарий) — отказ, а не
//! догадка. Токен несёт смещения в байтах: по ним видно, что два токена идут вплотную.

use crate::literal::Str;

/// Токен: идентификатор (в том числе сырой `r#x`), знак, строка (обычная или сырая) с содержимым,
/// другой литерал целиком или время жизни.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tok<'a> {
    Ident(&'a str),
    Punct(char),
    /// Обычная или сырая строка: единственный литерал, у которого есть значение (решение 70).
    Str(Str<'a>),
    /// Литерал без содержимого: число, символ, байтовая и C-строка.
    Lit,
    Lifetime,
}

/// Токен, строки (с 1), на которых он начинается и кончается, и его смещения в тексте в байтах
/// (`start` включительно, `stop` исключительно): по ним видно, что два токена идут вплотную.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Token<'a> {
    pub tok: Tok<'a>,
    pub line: usize,
    pub end: usize,
    pub start: usize,
    pub stop: usize,
}

/// Комментарий: строчный `//`, `///`, `//!` или блочный `/* */`, `/** */`, `/*! */` (вложенный
/// блочный входит в охватывающий целиком). Документирующий комментарий — тот же комментарий:
/// лексер их не различает.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Comment<'a> {
    /// Строка (с 1), на которой комментарий начинается.
    pub line: usize,
    /// Текст между ограничителями: без начальных `//` или `/*` и без конечных `*/`. Третий знак
    /// документирующего комментария (`/`, `!`, `*`) остаётся в тексте. В строчном комментарии
    /// перевода строки нет, в блочном он может быть.
    pub body: &'a str,
}

struct Lexer<'a> {
    text: &'a str,
    b: &'a [u8],
    i: usize,
    /// Смещение, с которого начался разбираемый сейчас токен.
    from: usize,
    line: usize,
    out: Vec<Token<'a>>,
    comments: Vec<Comment<'a>>,
}

/// Разбор текста в токены и комментарии, в порядке следования. Ошибка — незакрытая строка, символ
/// или блочный комментарий.
pub(crate) fn lex(text: &str) -> Result<(Vec<Token<'_>>, Vec<Comment<'_>>), String> {
    let mut lx = Lexer {
        text,
        b: text.as_bytes(),
        i: 0,
        from: 0,
        line: 1,
        out: Vec::new(),
        comments: Vec::new(),
    };
    let mut rest = text;
    if let Some(after_bom) = text.strip_prefix('\u{feff}') {
        lx.i = '\u{feff}'.len_utf8();
        rest = after_bom;
    }
    // Шебанг `#!/…` — не атрибут; `#![` — внутренний атрибут.
    if rest.starts_with("#!") && !rest.starts_with("#![") {
        while lx.i < lx.b.len() && lx.b[lx.i] != b'\n' {
            lx.i += 1;
        }
    }
    while lx.i < lx.b.len() {
        lx.step()?;
    }
    Ok((lx.out, lx.comments))
}

fn is_ident_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c >= 0x80
}

fn is_ident_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c >= 0x80
}

impl<'a> Lexer<'a> {
    fn push(&mut self, tok: Tok<'a>, line: usize) {
        self.out.push(Token {
            tok,
            line,
            end: self.line,
            start: self.from,
            stop: self.i,
        });
    }

    fn at(&self, offset: usize) -> u8 {
        self.b.get(self.i + offset).copied().unwrap_or(0)
    }

    /// Срез текста по смещениям, которые нашёл сам лексер: они стоят на границах символов, а если
    /// нет — это ошибка лексера, а не паника.
    fn slice(&self, from: usize, to: usize) -> Result<&'a str, String> {
        self.text.get(from..to).ok_or_else(|| {
            format!(
                "line {}: lexer offsets {from}..{to} are not on character boundaries",
                self.line
            )
        })
    }

    fn ident_run(&mut self) -> Result<&'a str, String> {
        let start = self.i;
        while self.i < self.b.len() && is_ident_byte(self.b[self.i]) {
            self.i += 1;
        }
        self.slice(start, self.i)
    }

    fn step(&mut self) -> Result<(), String> {
        let c = self.b[self.i];
        let line = self.line;
        self.from = self.i;
        match c {
            b'\n' => {
                self.line += 1;
                self.i += 1;
            }
            b' ' | b'\t' | b'\r' | 0x0b | 0x0c => self.i += 1,
            b'/' if self.at(1) == b'/' => {
                let from = self.i + 2;
                while self.i < self.b.len() && self.b[self.i] != b'\n' {
                    self.i += 1;
                }
                self.comments.push(Comment {
                    line,
                    body: self.slice(from, self.i)?,
                });
            }
            b'/' if self.at(1) == b'*' => self.block_comment()?,
            b'"' => {
                self.i += 1;
                let body = self.i;
                self.cooked_string(line)?;
                let value = self.slice(body, self.i - 1)?;
                self.push(Tok::Str(Str::new(value, false)), line);
            }
            b'\'' => self.quote(line)?,
            c if c.is_ascii_digit() => {
                self.number();
                self.push(Tok::Lit, line);
            }
            c if is_ident_start(c) => self.word(line)?,
            c => {
                self.i += 1;
                self.push(Tok::Punct(char::from(c)), line);
            }
        }
        Ok(())
    }

    /// Блочный комментарий с вложенностью; незакрытый — ошибка.
    fn block_comment(&mut self) -> Result<(), String> {
        let start = self.line;
        let from = self.i + 2;
        let mut depth = 0usize;
        while self.i < self.b.len() {
            match (self.b[self.i], self.at(1)) {
                (b'/', b'*') => {
                    depth += 1;
                    self.i += 2;
                }
                (b'*', b'/') if depth == 1 => {
                    self.i += 2;
                    let body = self.slice(from, self.i - 2)?;
                    self.comments.push(Comment { line: start, body });
                    return Ok(());
                }
                (b'*', b'/') => {
                    depth -= 1;
                    self.i += 2;
                }
                (b'\n', _) => {
                    self.line += 1;
                    self.i += 1;
                }
                _ => self.i += 1,
            }
        }
        Err(format!("line {start}: unterminated block comment"))
    }

    /// Тело обычной строки после открывающей кавычки; `\` экранирует следующий байт.
    fn cooked_string(&mut self, start: usize) -> Result<(), String> {
        while self.i < self.b.len() {
            match self.b[self.i] {
                b'\\' => {
                    self.line += usize::from(self.at(1) == b'\n');
                    self.i += 2;
                }
                b'"' => {
                    self.i += 1;
                    return Ok(());
                }
                b'\n' => {
                    self.line += 1;
                    self.i += 1;
                }
                _ => self.i += 1,
            }
        }
        Err(format!("line {start}: unterminated string literal"))
    }

    /// Сырая строка: `self.i` стоит на первой `#` или на `"`; `hashes` решёток. Возвращает тело строки.
    fn raw_string(&mut self, hashes: usize, start: usize) -> Result<&'a str, String> {
        self.i += hashes + 1;
        let body = self.i;
        while self.i < self.b.len() {
            if self.b[self.i] == b'"' && (1..=hashes).all(|k| self.at(k) == b'#') {
                let tail = self.i;
                self.i += hashes + 1;
                return self.slice(body, tail);
            }
            if self.b[self.i] == b'\n' {
                self.line += 1;
            }
            self.i += 1;
        }
        Err(format!("line {start}: unterminated raw string literal"))
    }

    /// Символьный литерал `'x'` или `'\…'` (за `'` на `self.i`); конец за закрывающей кавычкой.
    fn char_literal_end(&self) -> Option<usize> {
        let rest = self.text.get(self.i + 1..)?;
        let first = rest.chars().next()?;
        if first == '\\' {
            // Экранированный символ: пропускаем `\` и следующий символ, дальше до `'`.
            let skip = 1 + rest.get(1..)?.chars().next()?.len_utf8();
            let close = rest.get(skip..)?.find('\'')?;
            return Some(self.i + 1 + skip + close + 1);
        }
        let len = first.len_utf8();
        (self.b.get(self.i + 1 + len) == Some(&b'\'')).then_some(self.i + 1 + len + 1)
    }

    /// `'` — символьный литерал или время жизни/метка.
    fn quote(&mut self, line: usize) -> Result<(), String> {
        if let Some(end) = self.char_literal_end() {
            self.i = end;
            self.push(Tok::Lit, line);
        } else if is_ident_start(self.at(1)) {
            self.i += 1;
            self.ident_run()?;
            self.push(Tok::Lifetime, line);
        } else {
            self.i += 1;
            self.push(Tok::Punct('\''), line);
        }
        Ok(())
    }

    /// Число: цифры, буквы суффикса, `_` и дробная точка перед цифрой.
    fn number(&mut self) {
        while self.i < self.b.len() {
            let c = self.b[self.i];
            if c.is_ascii_alphanumeric() || c == b'_' || (c == b'.' && self.at(1).is_ascii_digit())
            {
                self.i += 1;
            } else {
                break;
            }
        }
    }

    /// Слово `r`, `br` или `cr`: за ним сырая строка, сырой идентификатор или обычный идентификатор.
    fn raw_word(&mut self, word: &'a str, start: usize, line: usize) -> Result<(), String> {
        let hashes = (0..self.b.len())
            .take_while(|&k| self.at(k) == b'#')
            .count();
        if self.at(hashes) == b'"' {
            let body = self.raw_string(hashes, line)?;
            // Только `r"…"` — строка со значением; `br"…"` и `cr"…"` — байтовая и C-строка.
            let tok = if word == "r" {
                Tok::Str(Str::new(body, true))
            } else {
                Tok::Lit
            };
            self.push(tok, line);
        } else if word == "r" && hashes == 1 && is_ident_start(self.at(1)) {
            // Сырой идентификатор `r#type`: остаётся одним токеном с префиксом.
            self.i += 1;
            self.ident_run()?;
            let raw = self.slice(start, self.i)?;
            self.push(Tok::Ident(raw), line);
        } else {
            self.push(Tok::Ident(word), line);
        }
        Ok(())
    }

    /// Слово: идентификатор, ключевое слово или префикс литерала (`r`, `b`, `br`, `c`, `cr`).
    fn word(&mut self, line: usize) -> Result<(), String> {
        let start = self.i;
        let word = self.ident_run()?;
        match word {
            "b" | "c" if self.at(0) == b'"' => {
                self.i += 1;
                self.cooked_string(line)?;
                self.push(Tok::Lit, line);
            }
            "b" if self.at(0) == b'\'' => match self.char_literal_end() {
                Some(end) => {
                    self.i = end;
                    self.push(Tok::Lit, line);
                }
                None => return Err(format!("line {line}: malformed byte literal")),
            },
            "r" | "br" | "cr" => self.raw_word(word, start, line)?,
            _ => self.push(Tok::Ident(word), line),
        }
        Ok(())
    }
}
