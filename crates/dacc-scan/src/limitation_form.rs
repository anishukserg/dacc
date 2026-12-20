//! Форма значения поля `status` записи `limitation!`, прочитанная из ТЕКСТА записи
//! (работа w-limitation-accepted, ADR-2026-077/078; перенесена в скан работой
//! w-limitation-status-agreement): единственный разбор, которым пользуются скан и
//! команды `dacc-cli`. Текст читается разбором полей ([`crate::record_text`]), а
//! не вычисляется: арбитр — компилятор, который видит значение `const`, условия,
//! чужого пути или типа с тем же именем. Скан порождает по каждой записи
//! утверждение, что класс, прочитанный здесь, совпадает с классом значения,
//! которое видит компилятор (`dacc_work::limitation_status_class`): тип-тень и
//! любое иное расхождение — ошибка сборки со slug записи. Поэтому узнаются ровно
//! три литеральные формы — `LimitationStatus::Live`,
//! `LimitationStatus::Accepted(NonEmptyStr::new("…"))` и
//! `LimitationStatus::Resolved(crate::work::w_…)`, — а запись без секции `status`
//! живая, как умолчание поля. Перед `LimitationStatus` и перед `NonEmptyStr`
//! допустим путь из любого числа сегментов `ident::` (`dacc::LimitationStatus::…`,
//! `dacc_core::NonEmptyStr::new`): имя читается, путь не вычисляется. Аргумент
//! `Resolved` путём не расширяется. Любое иное выражение разбор не называет
//! (`None`): скан такую запись не утверждает, команды называют её `unreadable`.

use crate::record_text::{field_value, record_fields, string_literal};

/// Одна из трёх литеральных форм значения поля `status`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatusForm {
    /// Ограничение живо.
    Live,
    /// Принято; причина — первый строковый литерал, пустая — `None`.
    Accepted(Option<String>),
    /// Slug работы, снявшей ограничение.
    Resolved(String),
}

/// Содержимое единственной пары скобок в начале `text`: `(…)` и больше ничего,
/// кроме пробелов. Скобки внутри строкового литерала не считаются; висячая
/// запятая перед закрывающей скобкой допустима (так пишет rustfmt).
fn sole_argument(text: &str) -> Option<&str> {
    let inner = text.trim_start().strip_prefix('(')?;
    let mut depth = 1;
    let mut chars = inner.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '"' => loop {
                match chars.next()?.1 {
                    '\\' => {
                        chars.next()?;
                    }
                    '"' => break,
                    _ => {}
                }
            },
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    let argument = inner.get(..at)?.trim();
                    let argument = argument.strip_suffix(',').unwrap_or(argument);
                    return inner
                        .get(at + 1..)?
                        .trim()
                        .is_empty()
                        .then_some(argument.trim());
                }
            }
            _ => {}
        }
    }
    None
}

/// Значение, начинающееся с `prefix` после пробелов, и остаток за ним.
fn after<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    text.trim_start().strip_prefix(prefix)
}

/// Остаток значения за идентификатором `name`, перед которым стоит путь из любого
/// числа сегментов `ident::` (в том числе ни одного): `dacc::NonEmptyStr` и
/// `NonEmptyStr` — одно и то же имя. Идентификатор — буквы, цифры и `_`; пробел
/// внутри него, ведущий `::` и чужое имя вместо `name` путь не образуют.
fn after_path<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let mut rest = text;
    loop {
        rest = rest.trim_start();
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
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

/// Содержимое строкового литерала `"…"` и ничего рядом: `"…" + x`, `"…".into()`
/// и сырые строки — нет.
fn lone_string(text: &str) -> Option<String> {
    let body = text.strip_prefix('"')?;
    let mut chars = body.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '\\' => {
                chars.next()?;
            }
            '"' => {
                let alone = body.get(at + 1..)?.trim().is_empty();
                return alone.then(|| string_literal(text)).flatten();
            }
            _ => {}
        }
    }
    None
}

/// Форма значения поля `status`: только три литеральные формы, пробелы и
/// переносы между их частями и путь перед `LimitationStatus` и `NonEmptyStr`
/// допустимы. Всё иное — `None`.
fn form(value: &str) -> Option<StatusForm> {
    let variant = after(after_path(value, "LimitationStatus")?, "::")?.trim_start();
    if let Some(tail) = variant.strip_prefix("Live") {
        return tail.trim().is_empty().then_some(StatusForm::Live);
    }
    if let Some(tail) = variant.strip_prefix("Accepted") {
        let constructor = after(after_path(sole_argument(tail)?, "NonEmptyStr")?, "::")?;
        let reason = lone_string(sole_argument(after(constructor, "new")?)?)?;
        return Some(StatusForm::Accepted(
            Some(reason).filter(|r| !r.trim().is_empty()),
        ));
    }
    if let Some(tail) = variant.strip_prefix("Resolved") {
        let path: String = sole_argument(tail)?.split_whitespace().collect();
        let ident = path.strip_prefix("crate::work::")?;
        let rest = ident.strip_prefix("w_")?;
        let ident_chars = |c: char| c.is_ascii_alphanumeric() || c == '_';
        return (!rest.is_empty() && rest.chars().all(ident_chars))
            .then(|| StatusForm::Resolved(ident.replace('_', "-")));
    }
    None
}

impl StatusForm {
    /// Имя класса статуса — варианта `dacc_work::LimitationStatusClass`, который
    /// порождённое утверждение сверяет со значением, видимым компилятору.
    #[must_use]
    pub const fn class(&self) -> &'static str {
        match self {
            Self::Live => "Live",
            Self::Accepted(_) => "Accepted",
            Self::Resolved(_) => "Resolved",
        }
    }
}

/// Форма статуса записи `limitation!` по её тексту: запись без секции `status`
/// живая, как умолчание поля, одна из трёх литеральных форм называет себя, а любое
/// иное значение — `const`, условие, чужой путь, причина не строкой — даёт `None`:
/// компилятор может видеть в нём принятое или снятое, а разбор текста этого не знает.
#[must_use]
pub fn limitation_status_form(text: &str) -> Option<StatusForm> {
    let fields = record_fields(text);
    match field_value(&fields, "status") {
        None => Some(StatusForm::Live),
        Some(value) => form(value),
    }
}

#[cfg(test)]
#[path = "limitation_form_tests.rs"]
mod tests;
