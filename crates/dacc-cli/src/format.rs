//! Формат вывода вердикта (решение 22).
//!
//! Человекочитаемый вывод остаётся выводом по умолчанию; машинный включается
//! флагом `--format json`. Машинный вывод — JSON полями, чтобы потребитель
//! читал структуру, а не разбирал предложение.

use std::ffi::OsString;
use std::fmt::Write as _;

/// Формат вывода команды, выносящей вердикт.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    /// Человекочитаемый вывод (по умолчанию).
    Text,
    /// Машинный вывод: JSON полями.
    Json,
    /// Версионированный машинный контракт: XML (RFC-0003). Поддержан
    /// командами map и where.
    Xml,
}

/// Разбор значения `--format`. Ошибка называет допустимые значения.
pub fn parse(value: &str) -> Result<Format, String> {
    match value {
        "json" => Ok(Format::Json),
        "text" => Ok(Format::Text),
        "xml" => Ok(Format::Xml),
        other => Err(format!(
            "--format needs `json`, `text` or `xml`, not `{other}`"
        )),
    }
}

/// Формат из аргументов: `--format json|text` в любом месте до первого `--`.
/// Всё после `--` — не флаги команды: пути `commit` и аргументы тестового бинаря
/// `run`, у которого свой `--format`. Для негодного значения или отсутствия —
/// `Text`: ошибку самого флага печатает разборщик аргументов команды, а она
/// обязана остаться человекочитаемой.
pub fn scan(args: &[OsString]) -> Format {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg.to_str() == Some("--") {
            break;
        }
        if arg.to_str() == Some("--format") {
            if let Some(format) = iter
                .next()
                .and_then(|value| value.to_str())
                .and_then(|value| parse(value).ok())
            {
                return format;
            }
        }
    }
    Format::Text
}

/// Строка JSON в двойных кавычках, с экранированием.
pub fn string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 || c == '\u{7f}' => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_accepts_json_text_and_xml() {
        assert_eq!(parse("json"), Ok(Format::Json));
        assert_eq!(parse("text"), Ok(Format::Text));
        assert_eq!(parse("xml"), Ok(Format::Xml));
        parse("yaml").expect_err("формат yaml не поддерживается");
    }

    #[test]
    fn scan_reads_the_flag_anywhere() {
        let args = |words: &[&str]| words.iter().map(OsString::from).collect::<Vec<_>>();
        assert_eq!(scan(&args(&["--format", "json"])), Format::Json);
        assert_eq!(scan(&args(&["state", "--format", "json"])), Format::Json);
        assert_eq!(scan(&args(&["--format", "json", "state"])), Format::Json);
        assert_eq!(scan(&args(&["state"])), Format::Text);
        // Негодное значение флага — Text: ошибку печатает разборщик команды.
        assert_eq!(scan(&args(&["--format", "yaml"])), Format::Text);
        assert_eq!(scan(&args(&["--format", "xml"])), Format::Xml);
    }

    /// После `--` флаги — не команды: `--format json` там принадлежит тестовому
    /// бинарю или пути.
    #[test]
    fn scan_stops_at_the_double_dash() {
        let args = |words: &[&str]| words.iter().map(OsString::from).collect::<Vec<_>>();
        assert_eq!(
            scan(&args(&["test", "--", "--format", "json"])),
            Format::Text
        );
        assert_eq!(
            scan(&args(&[
                "test", "--format", "json", "--", "--format", "text"
            ])),
            Format::Json
        );
    }

    #[test]
    fn string_escapes_quotes_backslashes_and_control() {
        assert_eq!(string("plain"), "\"plain\"");
        assert_eq!(string("a\"b"), "\"a\\\"b\"");
        assert_eq!(string("a\\b"), "\"a\\\\b\"");
        assert_eq!(string("a\nb"), "\"a\\nb\"");
        assert_eq!(string("a\tb"), "\"a\\tb\"");
    }
}
