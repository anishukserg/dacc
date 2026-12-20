//! Текстовый разбор полей записи реестра: единое место, откуда читают запись и
//! скан (статус ограничения, `limitation_form`), и команды `dacc-cli`
//! (`record`, работа w-access-split; перенесён в скан работой
//! w-limitation-status-agreement, чтобы разбор был один). Комментарии снимаются
//! по лексике, строковые литералы не трогаются, значение читается
//! сбалансированной группой до запятой или `;` верхнего уровня: `;` открывает
//! секцию необязательных полей (ADR-2026-076), её поля читаются как обычные.
//! Форма записи не даёт спрятать значение в комментарий, перенос строки или
//! мультилайн.

/// Индекс за последним символом префикса `chars[start..]`, все символы которого
/// удовлетворяют `keep`.
fn run_end(chars: &[char], start: usize, keep: impl Fn(char) -> bool) -> usize {
    let rest = chars.get(start..).unwrap_or_default();
    start + rest.iter().take_while(|&&c| keep(c)).count()
}

/// Символы `chars[from..to]` строкой; конец за пределами текста обрезается.
fn text_between(chars: &[char], from: usize, to: usize) -> String {
    let end = to.min(chars.len());
    chars.get(from..end).unwrap_or_default().iter().collect()
}

/// Начало сырой строки: `r"`, `r#"` … и не хвост другого имени.
fn is_raw_start(chars: &[char], at: usize) -> bool {
    if at > 0
        && chars
            .get(at - 1)
            .is_some_and(|&c| c.is_alphanumeric() || c == '_')
    {
        return false;
    }
    let next = run_end(chars, at + 1, |c| c == '#');
    chars.get(next) == Some(&'"')
}

/// Индекс за закрывающей кавычкой; `i` — первый символ за открывающей кавычкой, `hashes` — число
/// `#` сырой строки (0 — обычная строка с экранированием). Зовёт её только `skip_literal`, общая
/// лексика записи и шага правил калитки.
fn skip_string(chars: &[char], mut i: usize, hashes: usize) -> usize {
    while let Some(&c) = chars.get(i) {
        let closes = chars
            .get(i + 1..)
            .unwrap_or_default()
            .iter()
            .take(hashes)
            .all(|&h| h == '#')
            && chars.len() - i > hashes;
        match c {
            '\\' if hashes == 0 => i += 2,
            '"' if closes => return i + 1 + hashes,
            _ => i += 1,
        }
    }
    chars.len()
}

/// Символьный литерал (`'a'`, `'\n'`) пропускается, время жизни (`'a`) — нет.
fn skip_char(chars: &[char], at: usize) -> usize {
    match (chars.get(at + 1), chars.get(at + 2)) {
        (Some('\\'), _) => run_end(chars, at + 2, |c| c != '\'') + 1,
        (Some(_), Some('\'')) => at + 3,
        _ => at + 1,
    }
}

/// Индекс за литералом, который начинается в `at`: строка, сырая строка `r#"…"#` или символ
/// `'"'`; `None`, если в `at` литерала нет. Скобки, запятые и `//` внутри литерала не читаются
/// как разметка записи.
#[must_use]
pub fn skip_literal(chars: &[char], at: usize) -> Option<usize> {
    match chars.get(at)? {
        '"' => Some(skip_string(chars, at + 1, 0)),
        'r' if is_raw_start(chars, at) => {
            let quote = run_end(chars, at + 1, |c| c == '#');
            Some(skip_string(chars, quote + 1, quote - at - 1))
        }
        '\'' => Some(skip_char(chars, at)),
        _ => None,
    }
}

/// Индекс конца значения, начавшегося в `start`: первые `)`, `]`, `}`, `,` или `;`
/// верхнего уровня; строки и вложенные скобки не делят значение.
fn value_end(chars: &[char], start: usize) -> usize {
    let mut i = start;
    let mut level = 0i32;
    while let Some(&c) = chars.get(i) {
        if let Some(end) = skip_literal(chars, i) {
            i = end;
            continue;
        }
        match c {
            '(' | '[' | '{' => {
                level += 1;
                i += 1;
            }
            ')' | ']' | '}' | ',' | ';' if level == 0 => break,
            ')' | ']' | '}' => {
                level -= 1;
                i += 1;
            }
            _ => i += 1,
        }
    }
    i
}

/// Поле, чьё имя начинается в `at`, и индекс за его значением; имя без `:` поля
/// не даёт, и разбор продолжается за именем.
fn field_at(chars: &[char], at: usize) -> (usize, Option<(String, String)>) {
    let name_end = run_end(chars, at, |c| c.is_ascii_alphanumeric() || c == '_');
    let colon = run_end(chars, name_end, char::is_whitespace);
    if chars.get(colon) != Some(&':') {
        return (name_end, None);
    }
    let start = run_end(chars, colon + 1, char::is_whitespace);
    let end = value_end(chars, start);
    let value = text_between(chars, start, end);
    (
        end,
        Some((text_between(chars, at, name_end), value.trim().to_owned())),
    )
}

/// Поля записи: имя и значение в тексте макроса записи.
#[must_use]
pub fn record_fields(text: &str) -> Vec<(String, String)> {
    let chars: Vec<char> = strip_comments(text).chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let mut depth = 0i32;
    while let Some(&c) = chars.get(i) {
        if let Some(end) = skip_literal(&chars, i) {
            i = end;
            continue;
        }
        match c {
            '(' | '[' | '{' => {
                depth += 1;
                i += 1;
            }
            ')' | ']' | '}' => {
                depth -= 1;
                i += 1;
            }
            c if depth == 1 && (c.is_ascii_alphabetic() || c == '_') => {
                let (next, field) = field_at(&chars, i);
                out.extend(field);
                i = next;
            }
            _ => i += 1,
        }
    }
    out
}

/// Индекс за блочным комментарием, начавшимся в `start`. Блочные комментарии
/// вкладываются: счёт глубины снимает весь комментарий, а не до первого `*/`
/// (работа w-record-parsing-hardening).
fn skip_block_comment(chars: &[char], start: usize) -> usize {
    let mut i = start + 2;
    let mut depth = 1;
    while depth > 0 {
        let Some(&c) = chars.get(i) else { break };
        match (c, chars.get(i + 1)) {
            ('/', Some('*')) => {
                depth += 1;
                i += 2;
            }
            ('*', Some('/')) => {
                depth -= 1;
                i += 2;
            }
            _ => i += 1,
        }
    }
    i
}

/// Текст записи без комментариев: снятие идёт по лексике, строковые литералы
/// не трогаются — значение не спрятать в комментарий.
#[must_use]
pub fn strip_comments(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        if let Some(end) = skip_literal(&chars, i) {
            out.push_str(&text_between(&chars, i, end));
            i = end;
            continue;
        }
        match (c, chars.get(i + 1)) {
            ('/', Some('/')) => i = run_end(&chars, i, |c| c != '\n'),
            ('/', Some('*')) => i = skip_block_comment(&chars, i),
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

/// Остаток значения за идентификатором `name`, перед которым стоит путь из любого
/// числа сегментов `ident::` (в том числе ни одного): `dacc::NonEmptyStr` и
/// `NonEmptyStr` — одно и то же имя. Идентификатор — буквы, цифры и `_`; пробел
/// внутри него, ведущий `::` и чужое имя вместо `name` путь не образуют.
fn after_path<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let mut rest = text;
    loop {
        rest = rest.trim_start();
        let end = ident_end(rest);
        let (segment, tail) = rest.split_at(end);
        if segment.is_empty() {
            return None;
        }
        if segment == name {
            return Some(tail);
        }
        rest = tail.trim_start().strip_prefix("::")?;
    }
}

/// Длина идентификатора в начале `text`: буквы, цифры и `_`.
fn ident_end(text: &str) -> usize {
    text.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(text.len())
}

/// Остаток значения за `Enum::`, где `Enum` — `name` с путём из любого числа сегментов
/// перед ним (`dacc::Rating::Yes` и `Rating::Yes` — одно и то же): то, что названо после
/// `::`, без ведущих пробелов. Любое иное начало значения — `None`.
#[must_use]
pub fn after_enum<'a>(value: &'a str, name: &str) -> Option<&'a str> {
    let rest = after_path(value, name)?.trim_start().strip_prefix("::")?;
    Some(rest.trim_start())
}

/// Вариант без полей в значении `Enum::Variant` (путь перед `Enum` допустим): имя
/// варианта и ничего за ним. Скобки, второй сегмент, выражение — `None`: значение,
/// которое разбор не называет, компилятор может видеть иным.
#[must_use]
pub fn unit_variant<'a>(value: &'a str, name: &str) -> Option<&'a str> {
    let rest = after_enum(value, name)?;
    let (variant, tail) = rest.split_at(ident_end(rest));
    (!variant.is_empty() && tail.trim().is_empty()).then_some(variant)
}

/// Значение поля записи.
#[must_use]
pub fn field_value<'a>(fields: &'a [(String, String)], key: &str) -> Option<&'a str> {
    fields
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.as_str())
}

/// Текст escape-последовательности `\u{…}` после `u`: пустой, если за `u` нет `{`
/// (ничего не читается); `None`, если текст кончился или код не символ.
fn unicode_escape(chars: &mut std::str::Chars<'_>) -> Option<String> {
    if chars.next()? != '{' {
        return Some(String::new());
    }
    let hex: String = chars.by_ref().take_while(|&c| c != '}').collect();
    let code = u32::from_str_radix(&hex, 16)
        .ok()
        .and_then(char::from_u32)?;
    Some(code.to_string())
}

/// Первый строковый литерал значения — заголовок и строки записи.
/// Escape-последовательности читаются настоящими символами: `\n` — перевод
/// строки, `\u{…}` — символ по коду (работа w-record-parsing-hardening).
#[must_use]
pub fn string_literal(value: &str) -> Option<String> {
    let mut chars = value.split_once('"')?.1.chars();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                '0' => out.push('\0'),
                'u' => out.push_str(&unicode_escape(&mut chars)?),
                other => out.push(other),
            },
            '"' => return Some(out),
            c => out.push(c),
        }
    }
    None
}

#[cfg(test)]
#[path = "record_text_tests.rs"]
mod tests;
