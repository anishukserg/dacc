//! Статус ограничения (работа w-limitation-accepted, ADR-2026-077; статус —
//! ADR-2026-078): запись `limitation!` несёт в секции после `;` поле
//! `status: LimitationStatus::…`. Принятое называет причину и не требует
//! работы Divergence; снятое называет работу; живое — умолчание, и его
//! обязана объявить работа. Граница остаётся видна: `cargo dacc status`
//! называет число принятых, `ls limitation` — статус и причину или работу,
//! `show` — запись.
//!
//! Команды читают ТЕКСТ поля `status` разбором полей записи
//! ([`crate::record`]), а не вычисляют выражение: компилятор видит значение
//! `const`, условия или чужого пути, а команда — нет. Поэтому она узнаёт
//! ровно три литеральные формы — `LimitationStatus::Live`,
//! `LimitationStatus::Accepted(NonEmptyStr::new("…"))` и
//! `LimitationStatus::Resolved(crate::work::w_…)`, — а запись без секции
//! `status` живая, как умолчание поля. Любое иное выражение — статус
//! `unreadable`: он не живой и не принятый, `status` его не считает, а
//! фильтр `--status unreadable` его выдаёт; чтобы запись читалась, её
//! статус пишут одной из трёх форм. Что причина верна по смыслу и что тест
//! объявляющей работы был достаточным, не проверяет никто; что `Resolved(w)`
//! называет работу, снявшую ограничение, команда не сверяет с журналом.

use super::facts::Reading;
use super::{records, upgrade::subject_head};
use crate::record::{self, field_value, record_fields, string_literal};
use crate::work::Context;

/// Статус живого ограничения в `ls limitation` и в `show`.
pub(super) const LIVE: &str = "live";

/// Статус принятого ограничения в `ls limitation` и в `show`.
pub(super) const ACCEPTED: &str = "accepted";

/// Статус снятого ограничения в `ls limitation` и в `show`.
pub(super) const RESOLVED: &str = "resolved";

/// Статус значения, которое не одна из трёх литеральных форм, в `ls limitation`
/// и в `show`.
pub(super) const UNREADABLE: &str = "unreadable";

/// Одна из трёх литеральных форм значения поля `status`.
enum Form {
    Live,
    /// Причина принятого: первый строковый литерал; пустая — `None`.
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
                    let argument = inner[..at].trim();
                    let argument = argument.strip_suffix(',').unwrap_or(argument);
                    return inner[at + 1..].trim().is_empty().then_some(argument.trim());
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
                let alone = body[at + 1..].trim().is_empty();
                return alone.then(|| string_literal(text)).flatten();
            }
            _ => {}
        }
    }
    None
}

/// Форма значения поля `status`: только три литеральные формы, пробелы и
/// переносы между их частями допустимы. Всё иное — `None`.
fn form(value: &str) -> Option<Form> {
    let variant = after(after(value, "LimitationStatus")?, "::")?.trim_start();
    if let Some(tail) = variant.strip_prefix("Live") {
        return tail.trim().is_empty().then_some(Form::Live);
    }
    if let Some(tail) = variant.strip_prefix("Accepted") {
        let constructor = after(after(sole_argument(tail)?, "NonEmptyStr")?, "::")?;
        let reason = lone_string(sole_argument(after(constructor, "new")?)?)?;
        return Some(Form::Accepted(
            Some(reason).filter(|r| !r.trim().is_empty()),
        ));
    }
    if let Some(tail) = variant.strip_prefix("Resolved") {
        let path: String = sole_argument(tail)?.split_whitespace().collect();
        let ident = path.strip_prefix("crate::work::")?;
        let rest = ident.strip_prefix("w_")?;
        let ident_chars = |c: char| c.is_ascii_alphanumeric() || c == '_';
        return (!rest.is_empty() && rest.chars().all(ident_chars))
            .then(|| Form::Resolved(ident.replace('_', "-")));
    }
    None
}

/// Статус записи: слово словаря и его строка — причина принятого или работа
/// снятого. Команда читает текст поля, а не вычисляет выражение: запись без
/// секции `status` живая, одна из трёх литеральных форм называет свой статус,
/// а любое иное значение — `const`, условие, чужой путь, причина не строкой —
/// статус [`UNREADABLE`], потому что компилятор может видеть в нём принятое
/// или снятое, а команда этого не знает.
pub(super) fn status(text: &str) -> (String, Option<String>) {
    let fields = record_fields(text);
    let Some(value) = field_value(&fields, "status") else {
        return (LIVE.to_owned(), None);
    };
    match form(value) {
        Some(Form::Live) => (LIVE.to_owned(), None),
        Some(Form::Accepted(reason)) => (ACCEPTED.to_owned(), reason),
        Some(Form::Resolved(work)) => (RESOLVED.to_owned(), Some(work)),
        None => (UNREADABLE.to_owned(), None),
    }
}

/// Чтение записи: статус и его строка после заголовка (обрезанная, как subject
/// в `ls upgrade`), живое — один заголовок. Полей для `show` нет: причина и
/// работа стоят в теле записи как написаны.
pub(super) fn reading(text: &str) -> Reading {
    let title = record::title(text);
    let (status, payload) = status(text);
    match payload {
        Some(payload) => Reading {
            title: format!("{title} — {}", subject_head(&payload)),
            status,
            fields: None,
        },
        None => Reading {
            status,
            title,
            fields: None,
        },
    }
}

/// Число принятых ограничений реестра; каталога нет — принятых нет.
pub(super) fn accepted_count(context: &Context) -> usize {
    let dir = context
        .repo
        .root
        .join(format!("{}/limitation", context.repo.config.doc));
    records(&dir)
        .iter()
        .filter(|(_, text)| status(text).0 == ACCEPTED)
        .count()
}

/// Строка текстового ответа `status`: число и команда, как их увидеть.
pub(super) fn status_line(count: usize) -> String {
    format!("accepted limitations: {count} (cargo dacc ls limitation --status {ACCEPTED})\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(section: &str) -> String {
        format!(
            "dacc_work::limitation!(\"l-x\",\n    title: NonEmptyStr::new(\"Заголовок\"),\n    \
             violated: NonEmptyStr::new(\"Расхождение\"){section}\n);"
        )
    }

    /// Статус читается из текста поля после `;`: три литеральные формы называют
    /// свой статус, запись без секции живая, любое иное выражение —
    /// `unreadable`, а не живое: компилятор мог бы видеть в нём принятое.
    /// Пустая причина литеральной формы оставляет статус принятым: форма
    /// названа, а запись с пустой причиной не собирается вовсе.
    #[test]
    fn only_a_literal_form_names_the_status() {
        let accepted = record(
            ";\n    status: LimitationStatus::Accepted(NonEmptyStr::new(\"не чиним; цена, выше\"))",
        );
        assert_eq!(status(&accepted).0, "accepted");
        assert_eq!(status(&accepted).1.as_deref(), Some("не чиним; цена, выше"));
        let resolved = record(";\n    status: LimitationStatus::Resolved(crate::work::w_fix_x)");
        assert_eq!(status(&resolved).0, "resolved");
        assert_eq!(status(&resolved).1.as_deref(), Some("w-fix-x"));
        assert_eq!(status(&record("")).0, "live");
        assert_eq!(status(&record("")).1, None);
        for section in [
            "",
            ";",
            "; status: LimitationStatus::Live",
            "\n    // status: LimitationStatus::Accepted(NonEmptyStr::new(\"фальшь\"))",
        ] {
            assert_eq!(status(&record(section)).0, "live", "{section:?}");
            assert_eq!(status(&record(section)).1, None, "{section:?}");
        }
        let empty = record("; status: LimitationStatus::Accepted(NonEmptyStr::new(\" \"))");
        assert_eq!(status(&empty).0, "accepted");
        assert_eq!(status(&empty).1, None);
    }

    /// Перенос и пробелы между частями формы, висячие запятые rustfmt и скобки
    /// в причине форму не ломают.
    #[test]
    fn a_literal_form_may_be_wrapped_like_rustfmt_wraps_it() {
        let wrapped = record(
            ";\n    status: LimitationStatus::Accepted(\n        NonEmptyStr::new(\n            \"причина (со скобкой) и \\\"кавычкой\\\"\",\n        ),\n    )",
        );
        assert_eq!(status(&wrapped).0, "accepted");
        assert_eq!(
            status(&wrapped).1.as_deref(),
            Some("причина (со скобкой) и \"кавычкой\"")
        );
        let resolved = record(
            ";\n    status: LimitationStatus::Resolved(\n        crate::work::w_1_1_0_x,\n    )",
        );
        assert_eq!(status(&resolved).0, "resolved");
        assert_eq!(status(&resolved).1.as_deref(), Some("w-1-1-0-x"));
    }

    /// Всё, что не одна из трёх форм, — `unreadable`: компилятор видит в таком
    /// значении принятое или снятое, а команда выражений не вычисляет. Причина
    /// не строковым литералом и работа не путём `crate::work::w_…` — тоже.
    #[test]
    fn any_other_expression_is_unreadable() {
        let accepted = "LimitationStatus::Accepted(NonEmptyStr::new(\"x\"))";
        for value in [
            "HIDDEN".to_owned(),
            format!("if true {{ {accepted} }} else {{ LimitationStatus::Live }}"),
            format!("{{ {accepted} }}"),
            "if false { LimitationStatus::Live } else { LimitationStatus::Live }".to_owned(),
            "dacc_work::LimitationStatus::Live".to_owned(),
            "LimitationStatus::Live.clone()".to_owned(),
            "LimitationStatus::Accepted(REASON)".to_owned(),
            "LimitationStatus::Accepted(NonEmptyStr::new(REASON))".to_owned(),
            "LimitationStatus::Accepted(NonEmptyStr::new(\"a\" + \"b\"))".to_owned(),
            "LimitationStatus::Accepted(nonempty_str!(\"x\"))".to_owned(),
            "LimitationStatus::Accepted(NonEmptyStr::new(r\"x\"))".to_owned(),
            "LimitationStatus::Accepted(NonEmptyStr::new(\"x\"), 1)".to_owned(),
            "LimitationStatus::Resolved(WORK)".to_owned(),
            "LimitationStatus::Resolved(crate::work::fix_x)".to_owned(),
            "LimitationStatus::Resolved(crate::work::w_)".to_owned(),
            "LimitationStatus::Resolved(crate::slice::w_x)".to_owned(),
            "LimitationStatus::Resolved(other::crate::work::w_x)".to_owned(),
            "LimitationStatus::Resolved(crate::work::w_x.into())".to_owned(),
            "LimitationStatus::Archived".to_owned(),
            "LimitationStatus::Lively".to_owned(),
            String::new(),
        ] {
            let section = format!(";\n    status: {value}");
            assert_eq!(
                status(&record(&section)),
                ("unreadable".to_owned(), None),
                "{value:?}"
            );
        }
    }

    /// Статус и заголовок: принятая называет причину после заголовка, снятая —
    /// работу, живое и нечитаемое — прежний заголовок; прочерка вид не выдаёт.
    #[test]
    fn the_reading_names_the_status_and_its_payload() {
        let accepted = reading(&record(
            "; status: LimitationStatus::Accepted(NonEmptyStr::new(\"причина\"))",
        ));
        assert_eq!(accepted.status, "accepted");
        assert_eq!(accepted.title, "Заголовок — причина");
        let resolved = reading(&record(
            "; status: LimitationStatus::Resolved(crate::work::w_fix_x)",
        ));
        assert_eq!(resolved.status, "resolved");
        assert_eq!(resolved.title, "Заголовок — w-fix-x");
        let plain = reading(&record(""));
        assert_eq!(
            (plain.status.as_str(), plain.title.as_str()),
            ("live", "Заголовок")
        );
    }
}
