//! Крейт-проба членов-шаблонов: общая у тестов `members_glob*.rs` (работа w-members-glob).

// Каждый файл тестов пользуется своей частью помощников.
#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]

use crate::fixture::Fixture;
use dacc_rules::{check_member, MeasureBuf, Rule};
use std::path::Path;

/// Единственное нарушение крейта-пробы, когда правило в нём действует.
pub(crate) const VIOLATION: &str =
    "src/big.rs: r-size: 5 production lines, limit 3 — fix the violation or record known debt";

pub(crate) fn lines(limit: usize) -> MeasureBuf {
    MeasureBuf::FileLines {
        limit,
        test_limit: limit,
    }
}

/// Крейт с файлом длиннее предела: правило «не больше трёх строк» в нём срабатывает.
pub(crate) struct Probe(pub Fixture);

impl Probe {
    pub(crate) fn new() -> Probe {
        let f = Fixture::new();
        let mut body = String::new();
        for i in 0..5 {
            body.extend(["pub fn f", &i.to_string(), "() {}\n"]);
        }
        f.file("src/lib.rs", "pub mod big;\n")
            .file("src/big.rs", &body);
        Probe(f)
    }

    /// Действует ли правило с членами `members` в члене `name`. Любой другой вердикт, чем молчание
    /// или единственное нарушение пробы (отказ шаблона, например), роняет тест с текстом вердикта.
    pub(crate) fn applies(&self, members: &[&str], name: &str) -> bool {
        let rule = Rule::new("r-size", lines(3)).with_members(members);
        let verdict = check_member(
            Some(name),
            &self.0 .0,
            Path::new("src/lib.rs"),
            &[rule],
            &[],
        );
        if verdict.errors.is_empty() {
            return false;
        }
        assert_eq!(verdict.errors, [VIOLATION], "{members:?} on `{name}`");
        true
    }
}
