//! Статус ограничения (работа w-limitation-accepted, ADR-2026-077; статус —
//! ADR-2026-078): запись `limitation!` несёт в секции после `;` поле
//! `status: LimitationStatus::…`. Принятое называет причину и не требует
//! работы Divergence; снятое называет работу; живое — умолчание, и его
//! обязана объявить работа. Граница остаётся видна: `cargo dacc status`
//! называет число принятых, `ls limitation` — статус и причину или работу,
//! `show` — запись.
//!
//! Команды читают ТЕКСТ поля `status` общим разбором скана
//! (`dacc_scan::limitation_form`), а не вычисляют выражение: форма и слово
//! словаря — его, а здесь только слова `ls limitation`, `show` и `status`.
//! Запись узнаёт ровно три литеральные формы, запись без секции `status` живая,
//! как умолчание поля; любое иное выражение — статус `unreadable`: он не живой
//! и не принятый, `status` не считает его принятым и называет числом и первыми
//! slug'ами (код выхода и вердикт прежние), а фильтр `--status unreadable` его
//! выдаёт; чтобы запись читалась, её статус пишут одной из трёх форм.
//!
//! Тип-тень в файле записи — `mod LimitationStatus { pub(super) const Live: … =
//! …Accepted(…) }` под allow и `status: LimitationStatus::Live` — больше не
//! граница: скан порождает по каждой читаемой записи утверждение, что класс из
//! текста совпадает с тем, что видит компилятор, и расхождение — ошибка сборки
//! со slug записи (работа w-limitation-status-agreement). Что причина верна по
//! смыслу и что тест объявляющей работы был достаточным, не проверяет никто; что
//! `Resolved(w)` называет приземлённую работу Divergence с slug записи или Defect
//! и что ни одна работа Divergence записи не в работе, команда не сверяет с
//! журналом: это судит сборка реестра (храповик `limitation_lifecycle`), а связь
//! работы Defect с записью не проверяет никто.

use super::facts::Reading;
use super::form::json_string;
use super::{records, upgrade::subject_head};
use crate::record;
use crate::work::Context;
use dacc_scan::limitation_form::{limitation_status_form, StatusForm};

/// Статус живого ограничения в `ls limitation` и в `show`.
pub(super) const LIVE: &str = "live";

/// Статус принятого ограничения в `ls limitation` и в `show`.
pub(super) const ACCEPTED: &str = "accepted";

/// Статус снятого ограничения в `ls limitation` и в `show`.
pub(super) const RESOLVED: &str = "resolved";

/// Статус значения, которое не одна из трёх литеральных форм, в `ls limitation`
/// и в `show`.
pub(super) const UNREADABLE: &str = "unreadable";

/// Статус записи: слово словаря и его строка — причина принятого или работа
/// снятого. Команда читает текст поля, а не вычисляет выражение: запись без
/// секции `status` живая, одна из трёх литеральных форм называет свой статус,
/// а любое иное значение — `const`, условие, чужой путь, причина не строкой —
/// статус [`UNREADABLE`], потому что компилятор может видеть в нём принятое
/// или снятое, а команда этого не знает.
pub(super) fn status(text: &str) -> (String, Option<String>) {
    match limitation_status_form(text) {
        Some(StatusForm::Live) => (LIVE.to_owned(), None),
        Some(StatusForm::Accepted(reason)) => (ACCEPTED.to_owned(), reason),
        Some(StatusForm::Resolved(work)) => (RESOLVED.to_owned(), Some(work)),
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

/// Что `status` знает о статусах ограничений реестра.
pub(super) struct Census {
    /// Число принятых.
    pub accepted: usize,
    /// Slug'и записей со статусом `unreadable`, по порядку файлов.
    pub unreadable: Vec<String>,
}

/// Принятые и нечитаемые ограничения реестра; каталога нет — их нет.
pub(super) fn census(context: &Context) -> Census {
    let dir = context
        .repo
        .root
        .join(format!("{}/limitation", context.repo.config.doc));
    let mut census = Census {
        accepted: 0,
        unreadable: Vec::new(),
    };
    for (id, text) in records(&dir) {
        match status(&text).0.as_str() {
            ACCEPTED => census.accepted += 1,
            UNREADABLE => census.unreadable.push(id),
            _ => {}
        }
    }
    census
}

/// Строка текстового ответа `status`: число и команда, как их увидеть.
pub(super) fn status_line(count: usize) -> String {
    format!("accepted limitations: {count} (cargo dacc ls limitation --status {ACCEPTED})\n")
}

/// Сколько slug'ов нечитаемых записей называет ответ `status`.
const UNREADABLE_SHOWN: usize = 3;

/// Строка текстового ответа `status` о нечитаемых статусах: число, первые slug'и,
/// команда и подсказка. Запись легальна для компилятора: это сведение, а не отказ.
pub(super) fn unreadable_line(slugs: &[String]) -> String {
    let shown = slugs.iter().take(UNREADABLE_SHOWN).cloned();
    let mut named: Vec<String> = shown.collect();
    if slugs.len() > UNREADABLE_SHOWN {
        named.push(format!("+{} more", slugs.len() - UNREADABLE_SHOWN));
    }
    format!(
        "unreadable limitation statuses: {} ({}; cargo dacc ls limitation --status {UNREADABLE}): write the status in one of the three forms\n",
        slugs.len(),
        named.join(", ")
    )
}

/// Ключ машинного ответа `status` о нечитаемых статусах: число и первые slug'и. Ключ
/// стоит только у дерева с такими записями, ответ прочих не меняется ни на байт.
pub(super) fn unreadable_json(slugs: &[String]) -> String {
    if slugs.is_empty() {
        return String::new();
    }
    let named: Vec<String> = slugs
        .iter()
        .take(UNREADABLE_SHOWN)
        .map(|slug| json_string(slug))
        .collect();
    format!(
        "\"unreadable_limitations\": {{\"count\": {}, \"slugs\": [{}]}}, ",
        slugs.len(),
        named.join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Начало записи ограничения; секция после `;` дописывается тестом.
    const HEAD: &str = "limitation!(\"l-x\", title: NonEmptyStr::new(\"Заголовок\"), violated: NonEmptyStr::new(\"Р\")";

    /// Слова словаря называют форму, а строка после заголовка — причину принятого или работу снятого;
    /// живое и нечитаемое — прежний заголовок, прочерка вид не выдаёт. Сама форма читается общим
    /// разбором скана (`dacc_scan::limitation_form`, его тесты — там).
    #[test]
    fn the_reading_names_the_status_and_its_payload() {
        let read = |section: &str| reading(&format!("{HEAD}{section});"));
        let accepted = read("; status: LimitationStatus::Accepted(NonEmptyStr::new(\"причина\"))");
        assert_eq!(accepted.status, "accepted");
        assert_eq!(accepted.title, "Заголовок — причина");
        let resolved = read("; status: LimitationStatus::Resolved(crate::work::w_fix_x)");
        assert_eq!(resolved.status, "resolved");
        assert_eq!(resolved.title, "Заголовок — w-fix-x");
        for (section, word) in [
            ("", "live"),
            ("; status: LimitationStatus::Live", "live"),
            ("; status: HIDDEN", "unreadable"),
        ] {
            let plain = read(section);
            assert_eq!(
                (plain.status.as_str(), plain.title.as_str()),
                (word, "Заголовок"),
                "{section:?}"
            );
        }
        let empty = read("; status: LimitationStatus::Accepted(NonEmptyStr::new(\" \"))");
        assert_eq!(
            (empty.status.as_str(), empty.title.as_str()),
            ("accepted", "Заголовок")
        );
    }
}
