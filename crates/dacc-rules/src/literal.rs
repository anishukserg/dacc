//! Строковый литерал файла: обычная и сырая строка с содержимым (решение 70, работа
//! w-pattern-string-literal). Лексер отдаёт тело строки как есть, а значение — то, что видит
//! компилятор, — раскрывается по требованию: большинство строк кода никто не сопоставляет, и
//! раскрывать их все при чтении файла незачем.
//!
//! **Значение обычной строки.** Конец строки в исходнике — один перевод строки (`\r\n` читается как
//! `\n`, одинокий `\r` — ошибка, как у компилятора). Экранировки: `\n \r \t \\ \0 \" \'`, `\xNN` (две
//! шестнадцатеричные цифры, не больше `7F`), `\u{…}` (от одной до шести цифр с `_` после цифры,
//! скаляр Unicode без суррогатов) и продолжение строки — `\` с переводом строки, после которого
//! пропускаются пробелы, табуляции и переводы строк. Любая другая экранировка — ошибка.
//!
//! **Значение сырой строки** — её текст с тем же чтением конца строки, без экранировок.
//!
//! **Ошибка значения** — не ошибка лексера: файл с неверной экранировкой компилятор отвергнет сам, а
//! проверка правил должна дочитать его до конца. Такая строка просто не имеет значения и не
//! сопоставляется ни с чем. Байтовые и C-строки значения не имеют вовсе (`Tok::Lit`).

use std::borrow::Cow;

/// Строка файла, обычная или сырая: тело между кавычками (у сырой — после решёток) без изменений.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Str<'a> {
    body: &'a str,
    raw: bool,
}

impl<'a> Str<'a> {
    pub(crate) fn new(body: &'a str, raw: bool) -> Str<'a> {
        Str { body, raw }
    }

    /// Значение строки, как его видит компилятор; `None` — экранировка неверна (или одинокий `\r`).
    /// Без экранировок и `\r` значение — само тело, без копии.
    pub(crate) fn value(&self) -> Option<Cow<'a, str>> {
        let body = line_feeds(self.body)?;
        if self.raw {
            Some(body)
        } else {
            unescape(body)
        }
    }
}

/// Концы строк исходника как перевод строки: `\r\n` — `\n`; одинокий `\r` — `None`.
fn line_feeds(body: &str) -> Option<Cow<'_, str>> {
    if !body.contains('\r') {
        return Some(Cow::Borrowed(body));
    }
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' {
            // `\r\n` — один перевод строки: `\r` отбрасывается, `\n` остаётся.
            if chars.peek() != Some(&'\n') {
                return None;
            }
        } else {
            out.push(c);
        }
    }
    Some(Cow::Owned(out))
}

/// Шестнадцатеричная цифра.
fn hex(c: char) -> Option<u32> {
    c.to_digit(16)
}

/// Раскрытие экранировок обычной строки; `None` — неверная экранировка.
fn unescape(body: Cow<'_, str>) -> Option<Cow<'_, str>> {
    if !body.contains('\\') {
        return Some(body);
    }
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next()? {
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            't' => out.push('\t'),
            '\\' => out.push('\\'),
            '0' => out.push('\0'),
            '"' => out.push('"'),
            '\'' => out.push('\''),
            'x' => {
                let (high, low) = (hex(chars.next()?)?, hex(chars.next()?)?);
                let code = high * 16 + low;
                if code > 0x7f {
                    return None;
                }
                out.push(char::from_u32(code)?);
            }
            'u' => out.push(unicode(&mut chars)?),
            '\n' => {
                while chars
                    .next_if(|c| matches!(c, ' ' | '\t' | '\n' | '\r'))
                    .is_some()
                {}
            }
            _ => return None,
        }
    }
    Some(Cow::Owned(out))
}

/// Тело `\u{…}` после `\u`: фигурные скобки, от одной до шести цифр, `_` только после цифры.
fn unicode(chars: &mut impl Iterator<Item = char>) -> Option<char> {
    if chars.next()? != '{' {
        return None;
    }
    let (mut code, mut digits) = (0u32, 0usize);
    loop {
        match chars.next()? {
            '}' => break,
            '_' if digits > 0 => {}
            c => {
                code = code * 16 + hex(c)?;
                digits += 1;
                if digits > 6 {
                    return None;
                }
            }
        }
    }
    if digits == 0 {
        return None;
    }
    char::from_u32(code)
}
