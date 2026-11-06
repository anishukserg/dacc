//! Статус ограничения (работа w-limitation-accepted, ADR-2026-077; статус —
//! ADR-2026-078): запись `limitation!` несёт в секции после `;` поле
//! `status: LimitationStatus::…`. Принятое называет причину и не требует
//! работы Divergence; снятое называет работу; живое — умолчание, и его
//! обязана объявить работа. Граница остаётся видна: `cargo dacc status`
//! называет число принятых, `ls limitation` — статус и причину или работу,
//! `show` — запись. Статус читает разбор полей записи ([`crate::record`]),
//! как у остальных видов: комментарий и значение без варианта ограничения не
//! принимают. Статусом называет только то, что принимает компилятор; что
//! причина верна по смыслу и что тест объявляющей работы был достаточным, не
//! проверяет никто.

use super::facts::Reading;
use super::{records, upgrade::subject_head};
use crate::record::{self, field_value, record_fields, slug_of, string_literal, variant_name};
use crate::work::Context;

/// Статус живого ограничения в `ls limitation` и в `show`.
pub(super) const LIVE: &str = "live";

/// Статус принятого ограничения в `ls limitation` и в `show`.
pub(super) const ACCEPTED: &str = "accepted";

/// Статус снятого ограничения в `ls limitation` и в `show`.
pub(super) const RESOLVED: &str = "resolved";

/// Статус записи: слово словаря и его строка — причина принятого или работа
/// снятого. Значение поля `status` без известного варианта (`Live` в чужом
/// выражении, `None` чужого поля) и запись без секции читаются живыми, как их
/// принимает компилятор.
pub(super) fn status(text: &str) -> (String, Option<String>) {
    let fields = record_fields(text);
    let value = field_value(&fields, "status").map(str::trim);
    let variant = value.map(variant_name);
    match variant.as_deref() {
        Some("Accepted") => {
            let reason = value.and_then(string_literal);
            let named = reason.filter(|reason| !reason.trim().is_empty());
            (ACCEPTED.to_owned(), named)
        }
        Some("Resolved") => (RESOLVED.to_owned(), value.and_then(slug_of)),
        _ => (LIVE.to_owned(), None),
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

    /// Статус читается из варианта поля после `;`; всё, что компилятор не
    /// принял бы за известный вариант, читается живым. Причина, которую
    /// нельзя прочитать (пустая, чужая), оставляет статус принятым: вариант
    /// назван, а запись с пустой причиной не собирается вовсе.
    #[test]
    fn only_a_variant_with_a_string_names_the_status() {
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
            // Значение без варианта: компилятор принял бы такое поле живым.
            "; status: if false { LimitationStatus::Live } else { LimitationStatus::Live }",
        ] {
            assert_eq!(status(&record(section)).0, "live", "{section:?}");
            assert_eq!(status(&record(section)).1, None, "{section:?}");
        }
        let empty = record("; status: LimitationStatus::Accepted(NonEmptyStr::new(\" \"))");
        assert_eq!(status(&empty).0, "accepted");
        assert_eq!(status(&empty).1, None);
    }

    /// Статус и заголовок: принятая называет причину после заголовка, снятая —
    /// работу, живое — прежний заголовок; прочерка вид не выдаёт.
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
