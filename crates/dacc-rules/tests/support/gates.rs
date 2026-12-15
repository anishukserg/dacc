//! Общая часть тестов трёх гейтов пилота A на строковых литералах шаблона (работа
//! w-pattern-string-literal): фикстура-крейт, разбор мест из ошибок и суждение члена.

// Каждый файл тестов пользуется своей частью помощников.
#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 5 мест на 2026-12-15")]

use dacc_rules::{check_member, AllowEntry, Rule};
use std::path::Path;

pub use crate::fixture::Fixture;

/// Строки текста файла: номер строки — позиция в списке плюс один, поэтому ожидаемые строки читаются
/// прямо по фикстуре.
pub fn text(lines: &[&str]) -> String {
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// Пары «файл, строка» из текстов ошибок: по паре на вхождение, отсортированно. Список строк в
/// сообщении не должен быть свёрнут: свёрнутый список теряет места.
pub fn places(errors: &[String]) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for error in errors {
        let path = error.split(": ").next().expect("a path").to_owned();
        let (_, after) = error
            .split_once(" forbidden at line")
            .unwrap_or_else(|| panic!("not a forbidden-pattern error: {error}"));
        let list = after
            .trim_start_matches('s')
            .split(" — ")
            .next()
            .expect("lines")
            .trim();
        assert!(
            !list.contains("more"),
            "a folded list loses places: {error}"
        );
        for line in list.split(", ") {
            out.push((path.clone(), line.parse().expect("a line number")));
        }
    }
    out.sort();
    out
}

pub fn expect(items: &[(&str, &[usize])]) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = items
        .iter()
        .flat_map(|(path, lines)| lines.iter().map(move |line| ((*path).to_owned(), *line)))
        .collect();
    out.sort();
    out
}

pub fn judge(f: &Fixture, member: &str, rules: &[Rule], allow: &[AllowEntry]) -> Vec<String> {
    check_member(Some(member), &f.0, Path::new("src/lib.rs"), rules, allow).errors
}
