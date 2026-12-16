//! Общая часть тестов трёх гейтов пилота A на строковых литералах шаблона (работа
//! w-pattern-string-literal): фикстура-крейт, разбор мест из ошибок и суждение члена.

// Каждый файл тестов пользуется своей частью помощников.
#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]

use dacc_rules::{check_member, AllowEntry, Rule};
use std::path::Path;

pub(crate) use crate::fixture::Fixture;

/// Строки текста файла: номер строки — позиция в списке плюс один, поэтому ожидаемые строки читаются
/// прямо по фикстуре.
pub(crate) fn text(lines: &[&str]) -> String {
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// Пары «файл, строка» из текстов ошибок: по паре на вхождение, отсортированно. Список строк в
/// сообщении не должен быть свёрнут: свёрнутый список теряет места.
pub(crate) fn places(errors: &[String]) -> Result<Vec<(String, usize)>, String> {
    let mut out = Vec::new();
    for error in errors {
        let path = error
            .split(": ")
            .next()
            .ok_or_else(|| format!("no path in: {error}"))?
            .to_owned();
        let (_, after) = error
            .split_once(" forbidden at line")
            .ok_or_else(|| format!("not a forbidden-pattern error: {error}"))?;
        let list = after
            .trim_start_matches('s')
            .split(" — ")
            .next()
            .ok_or_else(|| format!("no lines in: {error}"))?
            .trim();
        if list.contains("more") {
            return Err(format!("a folded list loses places: {error}"));
        }
        for line in list.split(", ") {
            let number = line
                .parse()
                .map_err(|e| format!("not a line number `{line}` in {error}: {e}"))?;
            out.push((path.clone(), number));
        }
    }
    out.sort();
    Ok(out)
}

pub(crate) fn expect(items: &[(&str, &[usize])]) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = items
        .iter()
        .flat_map(|(path, lines)| lines.iter().map(move |line| ((*path).to_owned(), *line)))
        .collect();
    out.sort();
    out
}

pub(crate) fn judge(
    f: &Fixture,
    member: &str,
    rules: &[Rule],
    allow: &[AllowEntry],
) -> Vec<String> {
    check_member(Some(member), &f.0, Path::new("src/lib.rs"), rules, allow).errors
}
