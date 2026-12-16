//! Экранирование строк в JSON графа: каждое строковое поле проходит `escape`,
//! включая спецификацию среза. Ссылка `RfcRef` несёт slug, который скан
//! гарантирует безопасным, но сериализатор не должен на это полагаться, а
//! конструктор `__from_scan` позволяет собрать такую ссылку напрямую.

use dacc_core::{BlastRadius, NonEmptyStr, RfcRef, ThrustRef};
use dacc_work::Slice;

/// Позиция на `by` знаков дальше; переполнение — ошибка разбора.
fn advance(at: usize, by: usize) -> Result<usize, String> {
    at.checked_add(by)
        .ok_or_else(|| "position overflow".to_owned())
}

/// Разбор строкового литерала JSON с позиции открывающей кавычки: значение и
/// позиция после закрывающей. Неэкранированный управляющий знак или неверный
/// код после `\` — ошибка.
fn string(text: &[char], mut at: usize) -> Result<(String, usize), String> {
    if text.get(at) != Some(&'"') {
        return Err(format!("expected a string at {at}"));
    }
    at = advance(at, 1)?;
    let mut value = String::new();
    loop {
        match text.get(at).copied() {
            None => return Err("unterminated string".to_owned()),
            Some('"') => return Ok((value, advance(at, 1)?)),
            Some('\\') => {
                let code = text
                    .get(advance(at, 1)?)
                    .copied()
                    .ok_or("dangling backslash")?;
                match code {
                    '"' | '\\' | '/' => value.push(code),
                    'n' => value.push('\n'),
                    'r' => value.push('\r'),
                    't' => value.push('\t'),
                    'b' | 'f' => {}
                    'u' => at = advance(at, 4)?,
                    other => return Err(format!("bad escape \\{other}")),
                }
                at = advance(at, 2)?;
            }
            Some(c) if u32::from(c) < 0x20 => return Err("raw control character".to_owned()),
            Some(c) => {
                value.push(c);
                at = advance(at, 1)?;
            }
        }
    }
}

/// Значение строкового поля `"<key>": "…"` (первое вхождение ключа); разбор
/// идёт по правилам JSON, а не поиском закрывающей кавычки.
fn field(json: &str, key: &str) -> Result<String, String> {
    let text: Vec<char> = json.chars().collect();
    let needle: Vec<char> = format!("\"{key}\": ").chars().collect();
    let start = text
        .windows(needle.len())
        .position(|window| window == needle.as_slice())
        .ok_or_else(|| format!("no key {key}"))?;
    let (value, end) = string(&text, advance(start, needle.len())?)?;
    match text.get(end) {
        Some(',' | '}') => Ok(value),
        other => Err(format!("junk after the value of {key}: {other:?}")),
    }
}

#[test]
fn a_specification_with_quotes_and_backslashes_stays_valid_json() {
    let slice = Slice {
        id: "s-001",
        title: NonEmptyStr::new("Срез"),
        thrust: ThrustRef::__from_scan("t-001"),
        outcome: NonEmptyStr::new("Итог"),
        specification: RfcRef::__from_scan("rfc\"x\\y"),
        max_radius: BlastRadius::Crate,
        optional: dacc_work::SliceOptional::NONE,
    };
    let out = dacc_access::export_graph(&[], &[], &[], &[&slice], &[], &[], &[], "abc");
    let value = field(&out, "specification").unwrap_or_else(|error| panic!("{error}\n{out}"));
    assert_eq!(value, "rfc\"x\\y", "{out}");
}
