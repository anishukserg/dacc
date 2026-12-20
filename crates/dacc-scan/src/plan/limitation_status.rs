//! Сверка класса статуса ограничения с компилятором (работа
//! w-limitation-status-agreement, ограничение l-status-read-from-text): скан читает
//! класс из ТЕКСТА записи общим разбором ([`crate::limitation_form`]), компилятор
//! видит ЗНАЧЕНИЕ (`dacc_work::limitation_status_class`); тип-тень
//! `LimitationStatus` в файле записи, `const`, условие или иное расхождение — ошибка
//! вычисления константы со slug записи, а не молча неверное чтение команд.

use crate::{limitation_form::limitation_status_form, ScannedSlug};
use dacc_core::anchor_rules::slug_ident;
use std::{fmt::Write as _, fs};

/// Утверждения «класс статуса из текста записи совпадает с классом значения», по одному на
/// каждое ограничение, чей статус разбор текста узнал. Запись без файла, нечитаемая запись и
/// значение не из трёх литеральных форм не утверждаются: они легальны для компилятора, а
/// команды называют их `unreadable`. Читает файл записи (`ScannedSlug::file`) тем же
/// разбором, что команды `dacc-cli`, поэтому второго разбора формы нет.
/// Зовёт эту функцию только `emit_registry`: `build.rs`, собранный из отдельных функций, этой
/// сверки не получает (как и сверки храповика состояний).
#[must_use]
pub(crate) fn emit_limitation_status_checks(limitations: &[ScannedSlug]) -> String {
    let mut out = String::new();
    for l in limitations {
        let Some(form) = fs::read_to_string(&l.file)
            .ok()
            .and_then(|text| limitation_status_form(&text))
        else {
            continue;
        };
        if out.is_empty() {
            out.push_str(
                "// A limitation status read from its text agrees with the value the compiler sees — the compiler evaluates it.\n",
            );
        }
        let ident = slug_ident(&l.slug);
        let slug = l.slug.as_str();
        let class = form.class();
        let _ = writeln!(
            out,
            "const _: () = assert!(matches!(dacc_work::limitation_status_class(&{ident}::LIMITATION), dacc_work::LimitationStatusClass::{class}), \"dacc-scan: by its text the limitation {slug} has the status class {class}, the compiler evaluated otherwise (a type shadowing LimitationStatus or another expression hides the value from the text): write the status in one of the three literal forms\");",
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Status;

    fn entry(slug: &str, file: &str) -> ScannedSlug {
        ScannedSlug {
            slug: slug.to_owned(),
            status: Status::Draft,
            file: file.to_owned(),
        }
    }

    /// Записи без файла и пустой реестр утверждений не получают: класс читать неоткуда.
    #[test]
    fn a_record_without_a_file_gets_no_assertion() {
        assert_eq!(emit_limitation_status_checks(&[]), "");
        assert_eq!(
            emit_limitation_status_checks(&[entry("l-x", ""), entry("l-y", "/no/such/l-y.rs")]),
            ""
        );
    }

    /// Нечитаемая запись утверждения не получает, а читаемая рядом с ней — получает своё, с классом
    /// из текста и slug.
    #[test]
    fn an_unreadable_record_is_skipped_and_a_readable_one_is_named() {
        let dir = std::env::temp_dir().join(format!("dacc-scan-status-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap_or_default();
        let hidden = dir.join("l-hidden.rs");
        let accepted = dir.join("l-accepted.rs");
        fs::write(&hidden, "x!(\"l-hidden\", a: 1; status: HIDDEN);").unwrap_or_default();
        fs::write(
            &accepted,
            "x!(\"l-accepted\", a: 1; status: LimitationStatus::Accepted(NonEmptyStr::new(\"р\")));",
        )
        .unwrap_or_default();
        let out = emit_limitation_status_checks(&[
            entry("l-hidden", &hidden.display().to_string()),
            entry("l-accepted", &accepted.display().to_string()),
        ]);
        fs::remove_dir_all(&dir).unwrap_or_default();
        assert!(!out.contains("l_hidden"), "{out}");
        assert!(out.contains("l_accepted::LIMITATION"), "{out}");
        assert!(out.contains("LimitationStatusClass::Accepted)"), "{out}");
    }
}
