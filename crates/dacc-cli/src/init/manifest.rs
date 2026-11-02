//! Правка корневого манифеста `cargo dacc init` (решение 75): реестр — член рабочего пространства,
//! и в манифест он попадает построчно, без разбора TOML. Разбора TOML в инструменте нет и ради этого
//! не появится: узнаётся несколько форм, всё остальное — отказ с текстом строки, которую человек
//! добавляет сам. Узнаваемые формы:
//!
//! - `members = ["a", "b"]` в одну строку — член дописывается в конец списка;
//! - `members = [` и по строке на элемент — строка с членом дописывается после последнего;
//! - раздел `[workspace]` без `members` — строка `members` ставится сразу под заголовком;
//! - манифест пакета без раздела `[workspace]` — раздел дописывается в конец файла;
//! - манифеста нет — пишется виртуальное рабочее пространство.
//!
//! Комментарии и строки со знаками `#`, `[`, `]` читаются как текст, а не как структура; строки
//! многострочных значений пропускаются целиком. Правка ничего не теряет: каждая прежняя строка
//! остаётся, кроме последнего элемента списка, к которому может дописаться запятая.

/// Что делать с корневым манифестом.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Planned {
    /// Манифеста нет: пишется виртуальное рабочее пространство.
    Created(String),
    /// Манифест правится: новый текст целиком.
    Edited(String),
    /// Член уже назван в списке рабочего пространства: правка не нужна.
    Unchanged,
}

/// Форма манифеста, которую правка не узнаёт, и причина.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Unrecognized {
    pub(super) reason: String,
}

fn refuse<T>(reason: &str) -> Result<T, Unrecognized> {
    Err(Unrecognized {
        reason: reason.to_owned(),
    })
}

/// Строка манифеста с разбором, нужным правке.
struct Line<'a> {
    /// Строка целиком, с её переводом строки.
    raw: &'a str,
    /// Код без комментария и без перевода строки; пусто у пропущенной строки.
    code: &'a str,
}

impl Line<'_> {
    fn indent(&self) -> &str {
        &self.raw[..self.raw.len() - self.raw.trim_start().len()]
    }
}

/// Длина кода строки в байтах: до первого `#` вне строковых литералов.
fn code_len(line: &str) -> usize {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (at, c) in line.char_indices() {
        match quote {
            Some(open) => {
                if escaped {
                    escaped = false;
                } else if c == '\\' && open == '"' {
                    escaped = true;
                } else if c == open {
                    quote = None;
                }
            }
            None => match c {
                '"' | '\'' => quote = Some(c),
                '#' => return at,
                _ => {}
            },
        }
    }
    line.len()
}

/// Открывающий тройной ограничитель многострочной строки в коде строки, если значение на ней не
/// закрывается.
fn multiline_open(code: &str) -> Option<&'static str> {
    for delimiter in ["\"\"\"", "'''"] {
        let mut rest = code;
        let mut opened = false;
        while let Some(at) = rest.find(delimiter) {
            opened = !opened;
            rest = &rest[at + 3..];
        }
        if opened {
            return Some(delimiter);
        }
    }
    None
}

/// Строки манифеста; строки внутри многострочного значения не несут кода.
fn lines(text: &str) -> Vec<Line<'_>> {
    let mut out = Vec::new();
    let mut inside: Option<&str> = None;
    for raw in text.split_inclusive('\n') {
        let body = raw.trim_end_matches(['\n', '\r']);
        if let Some(delimiter) = inside {
            if body.contains(delimiter) {
                inside = None;
            }
            out.push(Line { raw, code: "" });
            continue;
        }
        let code = &body[..code_len(body)];
        inside = multiline_open(code);
        out.push(Line {
            raw,
            code: if inside.is_some() { "" } else { code },
        });
    }
    out
}

/// Имя таблицы заголовка `[имя]` без пробелов; `[[…]]` — не таблица, а массив таблиц.
fn header(code: &str) -> Option<String> {
    let code = code.trim();
    let inner = code.strip_prefix('[')?;
    if inner.starts_with('[') {
        return Some(String::from("[["));
    }
    let name = inner.split(']').next().unwrap_or_default();
    Some(name.chars().filter(|c| !c.is_whitespace()).collect())
}

/// Ключ строки: слово до `=` или `.`; `None`, если строка не присваивание.
fn key(code: &str) -> Option<&str> {
    let code = code.trim_start();
    let end = code
        .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_')))
        .unwrap_or(code.len());
    let rest = code[end..].trim_start();
    (end > 0 && (rest.starts_with('=') || rest.starts_with('.'))).then(|| &code[..end])
}

/// Строки-литералы в тексте кода и разрез вокруг каждой: предыдущий и следующий знак не пробел.
fn literals(code: &str) -> Vec<(String, Option<char>, Option<char>)> {
    let chars: Vec<char> = code.chars().collect();
    let mut out = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        let open = chars[at];
        if open != '"' && open != '\'' {
            at += 1;
            continue;
        }
        let mut value = String::new();
        let mut end = at + 1;
        while end < chars.len() && chars[end] != open {
            if chars[end] == '\\' && open == '"' && end + 1 < chars.len() {
                end += 1;
            }
            value.push(chars[end]);
            end += 1;
        }
        let before = chars[..at].iter().rev().find(|c| !c.is_whitespace());
        let after = chars
            .get(end + 1..)
            .and_then(|tail| tail.iter().find(|c| !c.is_whitespace()));
        out.push((value, before.copied(), after.copied()));
        at = end + 1;
    }
    out
}

/// Назван ли `member` элементом какого-нибудь списка манифеста: литерал, которому предшествует
/// `[` или `,`, а следует `,` или `]`. Так узнаётся строка, которую человек добавил сам после
/// отказа, даже если форма списка правке неизвестна. Цена — ложное срабатывание на чужой список с
/// тем же словом; оно оставляет манифест без правки, и сборка калитки это покажет.
fn listed_anywhere(parsed: &[Line<'_>], member: &str) -> bool {
    let code: String = parsed
        .iter()
        .map(|line| format!("{}\n", line.code))
        .collect();
    literals(&code).iter().any(|(value, before, after)| {
        value == member && matches!(before, Some('[' | ',')) && matches!(after, Some(',' | ']'))
    })
}

/// Манифест виртуального рабочего пространства из одного члена.
fn virtual_workspace(member: &str) -> String {
    format!("[workspace]\nresolver = \"2\"\nmembers = [\"{member}\"]\n")
}

/// План правки манифеста `manifest` (`None` — манифеста нет): член `member` входит в рабочее
/// пространство. Ошибка — форма, которую правка не узнаёт.
pub(super) fn plan(manifest: Option<&str>, member: &str) -> Result<Planned, Unrecognized> {
    let Some(text) = manifest else {
        return Ok(Planned::Created(virtual_workspace(member)));
    };
    let parsed = lines(text);
    match edit(text, &parsed, member) {
        Err(_) if listed_anywhere(&parsed, member) => Ok(Planned::Unchanged),
        other => other,
    }
}

fn edit(text: &str, parsed: &[Line<'_>], member: &str) -> Result<Planned, Unrecognized> {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut workspace = None;
    let mut has_package = false;
    for (at, line) in parsed.iter().enumerate() {
        match header(line.code) {
            Some(name) if name == "workspace" => {
                if workspace.replace(at).is_some() {
                    return refuse("the [workspace] section is defined more than once");
                }
            }
            Some(name) => has_package |= name == "package",
            None if key(line.code) == Some("workspace") => {
                return refuse("a key named workspace stands outside a [workspace] section");
            }
            None => {}
        }
    }
    let Some(start) = workspace else {
        return Ok(Planned::Edited(append_section(
            text,
            eol,
            has_package,
            member,
        )));
    };
    let end = parsed[start + 1..]
        .iter()
        .position(|line| header(line.code).is_some())
        .map_or(parsed.len(), |offset| start + 1 + offset);
    let members: Vec<usize> = (start + 1..end)
        .filter(|&at| key(parsed[at].code) == Some("members"))
        .collect();
    match members.as_slice() {
        [] => Ok(Planned::Edited(insert_members(parsed, start, eol, member))),
        [at] => edit_members(parsed, *at, end, eol, member),
        _ => refuse("the [workspace] section has more than one members key"),
    }
}

/// Манифест пакета без раздела `[workspace]`: раздел дописывается в конец файла.
fn append_section(text: &str, eol: &str, has_package: bool, member: &str) -> String {
    let mut out = text.to_owned();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push_str(eol);
    }
    if !out.is_empty() && !out.ends_with("\n\n") && !out.ends_with("\r\n\r\n") {
        out.push_str(eol);
    }
    out.push_str("[workspace]");
    out.push_str(eol);
    // Манифест без пакета — виртуальное рабочее пространство, и без `resolver` cargo берёт первый.
    if !has_package {
        out.push_str("resolver = \"2\"");
        out.push_str(eol);
    }
    out.push_str(&format!("members = [\"{member}\"]"));
    out.push_str(eol);
    out
}

/// Текст до начала строки `at` и после неё: правка строки или вставка рядом.
fn split_at_line<'a>(parsed: &[Line<'a>], at: usize) -> (String, String) {
    let before: String = parsed[..at].iter().map(|line| line.raw).collect();
    let after: String = parsed[at + 1..].iter().map(|line| line.raw).collect();
    (before, after)
}

/// Раздел `[workspace]` без `members`: строка ставится сразу под заголовком.
fn insert_members(parsed: &[Line<'_>], header_at: usize, eol: &str, member: &str) -> String {
    let (before, after) = split_at_line(parsed, header_at);
    let heading = parsed[header_at].raw;
    let terminator = if heading.ends_with('\n') { "" } else { eol };
    format!("{before}{heading}{terminator}members = [\"{member}\"]{eol}{after}")
}

/// Элементы-строки списка в тексте кода.
fn elements(code: &str) -> Vec<String> {
    literals(code)
        .into_iter()
        .map(|(value, _, _)| value)
        .collect()
}

/// Список `members` на строке `at`: в одну строку или по строке на элемент.
fn edit_members(
    parsed: &[Line<'_>],
    at: usize,
    section_end: usize,
    eol: &str,
    member: &str,
) -> Result<Planned, Unrecognized> {
    let code = parsed[at].code;
    let Some(open) = code.find('=').map(|eq| code[eq + 1..].trim_start()) else {
        return refuse("the members key has no value");
    };
    let Some(inside) = open.strip_prefix('[') else {
        return refuse("members is not a list");
    };
    // `]` вне строк на той же строке — список в одну строку.
    let value_start = code.len() - open.len() + 1;
    if let Some(close) = closing(inside) {
        if !inside[close + 1..].trim().is_empty() {
            return refuse("something follows the members list on its line");
        }
        if elements(&inside[..close]).iter().any(|name| name == member) {
            return Ok(Planned::Unchanged);
        }
        return Ok(Planned::Edited(one_line(
            parsed,
            at,
            value_start,
            close,
            member,
        )));
    }
    if !inside.trim().is_empty() {
        return refuse("the members list starts on a line with elements and ends on another");
    }
    multi_line(parsed, at, section_end, eol, member)
}

/// Позиция `]`, закрывающей список, в тексте после `[`; вне строковых литералов.
fn closing(inside: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (at, c) in inside.char_indices() {
        match quote {
            Some(open) => {
                if escaped {
                    escaped = false;
                } else if c == '\\' && open == '"' {
                    escaped = true;
                } else if c == open {
                    quote = None;
                }
            }
            None => match c {
                '"' | '\'' => quote = Some(c),
                ']' => return Some(at),
                _ => {}
            },
        }
    }
    None
}

/// Список в одну строку: член ставится перед закрывающей скобкой.
fn one_line(
    parsed: &[Line<'_>],
    at: usize,
    value_start: usize,
    close: usize,
    member: &str,
) -> String {
    let raw = parsed[at].raw;
    let start = value_start;
    let inner = &raw[start..start + close];
    let rest = &raw[start + close..];
    let head = &raw[..start];
    let kept = inner.trim_end();
    let line = if kept.trim().is_empty() {
        format!("{head}\"{member}\"{rest}")
    } else if kept.ends_with(',') {
        format!("{head}{kept} \"{member}\",{rest}")
    } else {
        format!("{head}{kept}, \"{member}\"{rest}")
    };
    let (before, after) = split_at_line(parsed, at);
    format!("{before}{line}{after}")
}

/// Список по строке на элемент: строка с членом — после последнего элемента.
fn multi_line(
    parsed: &[Line<'_>],
    at: usize,
    section_end: usize,
    eol: &str,
    member: &str,
) -> Result<Planned, Unrecognized> {
    let mut last = at;
    let mut closed = false;
    let mut names = Vec::new();
    for (index, line) in parsed.iter().enumerate().take(section_end).skip(at + 1) {
        let code = line.code;
        if let Some(close) = closing(code) {
            if !code[..close].trim().is_empty() || !code[close + 1..].trim().is_empty() {
                return refuse("the members list ends on a line that also holds an element");
            }
            closed = true;
            break;
        }
        if !code.trim().is_empty() {
            last = index;
            names.extend(elements(code));
        }
    }
    if !closed {
        return refuse("the members list is not closed by a line of its own");
    }
    if names.iter().any(|name| name == member) {
        return Ok(Planned::Unchanged);
    }
    let indent = if last == at {
        format!("{}    ", parsed[at].indent())
    } else {
        parsed[last].indent().to_owned()
    };
    let (before, after) = split_at_line(parsed, last);
    let mut line = parsed[last].raw.to_owned();
    let terminator = if line.ends_with('\n') { "" } else { eol };
    if last != at && !parsed[last].code.trim_end().ends_with(',') {
        let at_comma = parsed[last].code.trim_end().len();
        line.insert(at_comma, ',');
    }
    Ok(Planned::Edited(format!(
        "{before}{line}{terminator}{indent}\"{member}\",{eol}{after}"
    )))
}

#[cfg(test)]
#[path = "manifest_tests.rs"]
mod tests;
