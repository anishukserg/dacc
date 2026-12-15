//! Правила и помощники мер `MarkerNear` для файлов `tests/`: правило `unsafe {` с пометкой
//! `SAFETY:`, запись долга и текст сообщения.

// Каждый файл тестов пользуется своей частью помощников.
#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(
    clippy::unnecessary_safety_comment,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(unreachable_pub, reason = "LINT-DEBT: 6 мест на 2026-12-15")]

use crate::fixture::Fixture;
use dacc_rules::{AllowEntry, MeasureBuf, Rule};

pub fn marker_rule(
    id: &str,
    pattern: &str,
    marker: &str,
    window: usize,
    scope: &[&str],
    production_only: bool,
) -> Rule {
    Rule::new(
        id,
        MeasureBuf::MarkerNear {
            pattern: pattern.to_owned(),
            marker: marker.to_owned(),
            window,
            scope: scope.iter().map(|g| (*g).to_owned()).collect(),
            production_only,
        },
    )
}

/// `unsafe {` требует `SAFETY:` в пределах двух строк, кроме тестового кода.
pub fn safety_rule() -> Vec<Rule> {
    vec![marker_rule(
        "r-safety",
        "unsafe {",
        "SAFETY:",
        2,
        &["src/**"],
        true,
    )]
}

pub fn allow(path: &str, count: usize) -> AllowEntry {
    AllowEntry {
        rule: "r-safety".to_owned(),
        path: path.to_owned(),
        measure: count,
        discharge: "w-safety".to_owned(),
    }
}

pub const ACTION: &str = "fix the violation or record known debt";

/// Сообщение о вхождениях без пометки; `at` — «line 3» или «lines 2, 5».
pub fn unmarked(path: &str, at: &str) -> String {
    format!(
        "{path}: r-safety: pattern `unsafe{{` without marker `SAFETY:` within 2 lines at {at} — {ACTION}"
    )
}

/// Файл `src/a.rs` с телом `body` под единственной функцией; вердикт правила `r-safety`.
pub fn errors_of(body: &str) -> Vec<String> {
    let f = Fixture::new();
    f.file("src/a.rs", body);
    f.check(&safety_rule(), &[]).errors
}
