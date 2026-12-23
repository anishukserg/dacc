//! Чтение сообщений cargo из строк журнала (решение 71, работа w-build-dir-sweep): общий читатель
//! digest и журнала использования чистки. Разбор — `json_read`, без внешних зависимостей (решения
//! 13 и 14). Хвост после значения не делает строку «не сообщением cargo»: журнал шага nextest — один
//! файл на stdout и stderr, а nextest пишет пересланную строку cargo и её перевод строки двумя
//! записями, и текст stderr (`error`) ложится между ними. Значение с полем `reason` — сообщение
//! cargo, хвост судится как отдельная строка. Разрыв посреди значения — отказ с названным классом:
//! ридер судит строку, а не падает. Модуль не зависит от остального инструмента: журнал
//! использования читает его, не входя в цикл модулей слоя доступа.

use crate::json_read::{self, Value};

/// Почему читатель отверг строку: класс по тексту его отказа, без текста самой строки.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// Вход кончился посреди значения: строка обрезана.
    Cut,
    /// Вложенность глубже [`json_read::MAX_DEPTH`] уровней.
    TooDeep,
    /// Не JSON: чужой знак там, где значение продолжается иначе.
    NotJson,
}

/// Строка-объект cargo как значение JSON и хвост после него. Хвост не пуст, когда
/// stderr лёг между строкой и её переводом строки (шапка модуля); судит его вызывающий.
pub(crate) fn parse_line(line: &str) -> Result<(Value, &str), Refusal> {
    json_read::parse_prefix(line).map_err(|error| {
        if error.contains(json_read::TOO_DEEP) {
            Refusal::TooDeep
        } else if error.contains(json_read::CUT) {
            Refusal::Cut
        } else {
            Refusal::NotJson
        }
    })
}

/// Строка журнала, разобранная как сообщения cargo подряд: сообщения (значения с полем
/// `reason`), остаток строки после них и отказ читателя, если остаток начинается со значения,
/// которое читатель отверг. Остаток судит вызывающий, как отдельную строку.
pub(crate) struct Split<'a> {
    pub(crate) messages: Vec<Value>,
    pub(crate) rest: &'a str,
    pub(crate) refusal: Option<Refusal>,
}

pub(crate) fn split_line(line: &str) -> Split<'_> {
    let mut split = Split {
        messages: Vec::new(),
        rest: line,
        refusal: None,
    };
    while split.rest.starts_with('{') {
        match parse_line(split.rest) {
            Ok((value, tail)) if value.get("reason").and_then(Value::as_str).is_some() => {
                split.messages.push(value);
                split.rest = tail;
            }
            Ok(_) => break,
            Err(refusal) => {
                split.refusal = Some(refusal);
                break;
            }
        }
    }
    split
}

/// Сообщения cargo всего журнала — один читатель для digest и для журнала использования чистки
/// (работа w-build-dir-sweep): значения с полем `reason` из каждой строки, строки и хвосты, которые
/// читатель отверг или которые не сообщения, пропущены.
pub(crate) fn cargo_messages(text: &str) -> impl Iterator<Item = Value> + '_ {
    text.lines().flat_map(|line| split_line(line).messages)
}

/// Строка в форме сообщения cargo: объект, чьё первое поле — `reason` (cargo
/// пишет его первым). Нужна, чтобы отвергнутая читателем строка не пропадала
/// молча (см. границу в документации `digest_parse`).
pub(crate) fn is_cargo_shaped(line: &str) -> bool {
    line.starts_with("{\"reason\":")
}
