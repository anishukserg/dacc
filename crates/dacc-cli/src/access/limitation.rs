//! Принятые ограничения (работа w-limitation-accepted, ADR-2026-077): запись `limitation!`
//! с причиной в секции после `;` — `accepted: Some(NonEmptyStr::new("…"))`. Такое
//! ограничение не требует работы Divergence и не держит срез, а граница остаётся видна:
//! `cargo dacc status` называет их число, `ls limitation` — статус и причину, `show` — запись.
//! Причину читает разбор полей записи ([`crate::record`]), как у остальных видов: комментарий
//! и `accepted: None` ограничения не принимают. Принятым ограничение называет только то, что
//! принимает компилятор; что причина верна по смыслу, не проверяет никто.

use super::facts::Reading;
use super::{records, upgrade::subject_head};
use crate::record::{self, field_value, record_fields, string_literal, variant_name};
use crate::work::Context;

/// Статус принятого ограничения в `ls limitation` и в `show`.
pub(super) const ACCEPTED: &str = "accepted";

/// Причина принятого ограничения: значение поля `accepted`. Поле без `Some` (`None` или
/// чужое выражение) ограничения не принимает.
pub(super) fn accepted_reason(text: &str) -> Option<String> {
    let fields = record_fields(text);
    let value = field_value(&fields, "accepted")?;
    (variant_name(value) == "Some")
        .then(|| string_literal(value))
        .flatten()
        .filter(|reason| !reason.trim().is_empty())
}

/// Чтение записи: статус `accepted` и причина после заголовка (обрезанная, как subject в
/// `ls upgrade`), иначе прежний `-` и один заголовок. Полей для `show` нет: причина стоит
/// в теле записи как написана.
pub(super) fn reading(text: &str) -> Reading {
    let title = record::title(text);
    match accepted_reason(text) {
        Some(reason) => Reading {
            status: ACCEPTED.to_owned(),
            title: format!("{title} — {}", subject_head(&reason)),
            fields: None,
        },
        None => Reading {
            status: "-".to_owned(),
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
        .filter(|(_, text)| accepted_reason(text).is_some())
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

    /// Причина читается из значения поля после `;`; всё, что компилятор не принял бы за
    /// причину, ограничения не принимает.
    #[test]
    fn only_a_some_value_accepts() {
        let some = record(";\n    accepted: Some(NonEmptyStr::new(\"не чиним; цена, выше\"))");
        assert_eq!(
            accepted_reason(&some).as_deref(),
            Some("не чиним; цена, выше")
        );
        for section in [
            "",
            ";",
            "; accepted: None",
            "\n    // accepted: Some(NonEmptyStr::new(\"фальшь\"))",
            "; accepted: Some(NonEmptyStr::new(\" \"))",
            // Значение не `Some(…)`: компилятор принял бы такую запись непринятой.
            "; accepted: if false { Some(NonEmptyStr::new(\"x\")) } else { None }",
        ] {
            assert_eq!(accepted_reason(&record(section)), None, "{section:?}");
        }
    }

    /// Статус и заголовок: принятое называет причину после заголовка, прочие — прежнее.
    #[test]
    fn the_reading_names_the_status_and_the_reason() {
        let accepted = reading(&record("; accepted: Some(NonEmptyStr::new(\"причина\"))"));
        assert_eq!(accepted.status, "accepted");
        assert_eq!(accepted.title, "Заголовок — причина");
        let plain = reading(&record(""));
        assert_eq!(
            (plain.status.as_str(), plain.title.as_str()),
            ("-", "Заголовок")
        );
    }
}
