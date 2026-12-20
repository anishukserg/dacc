//! Поля записи `third_party!` для `ls`, `show` и `refs` (работы w-component-direct-deps и
//! w-component-columns): у записи нет жизненного цикла (статус «-»), заголовок — что даёт пакет,
//! поля — имя пакета, как в `Cargo.lock`, три оценки стандарта и обоснование. Оценку команда не
//! вычисляет: «в продукте» вычисляет скан по снимку и сверяет с записью при сборке реестра, а
//! здесь читается имя варианта из текста записи общим разбором скана
//! (`dacc_scan::record_text::unit_variant`), как и у остальных видов с полями. Оценка не той
//! формы называется `unreadable`, как статус ограничения; команда не отказывает.

use super::facts::{pair, text_or_null, Field, Reading};
use super::limitation::UNREADABLE;
use crate::record::{self, field_value, record_fields, string_literal};
use dacc_scan::record_text::unit_variant;

/// Имя варианта `Rating` в значении поля; значение другой формы (голый `Yes`,
/// псевдоним, константа) — [`UNREADABLE`], как у статуса ограничения: поля записи
/// обязательны, поэтому пустое место значило бы «текст не прочитан», и команда
/// говорит это словом, а не опускает поле.
fn rating(fields: &[(String, String)], key: &str) -> Field {
    let name = field_value(fields, key).and_then(|value| unit_variant(value, "Rating"));
    Field::Text(name.unwrap_or(UNREADABLE).to_owned())
}

/// Чтение записи: поля читает общий разбор записей ([`crate::record`]).
pub(super) fn reading(text: &str) -> Reading {
    let fields = record_fields(text);
    let literal = |key: &str| field_value(&fields, key).and_then(string_literal);
    Reading {
        status: "-".to_owned(),
        title: record::title(text),
        fields: Some(vec![
            pair("package", text_or_null(literal("package"))),
            pair("in_product", rating(&fields, "in_product")),
            pair("attack_surface", rating(&fields, "attack_surface")),
            pair("security_function", rating(&fields, "security_function")),
            pair("rationale", text_or_null(literal("rationale"))),
        ]),
    }
}
