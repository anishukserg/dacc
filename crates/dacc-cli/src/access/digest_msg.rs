//! Сообщение компилятора в digest и его места (решение 71, 73, работа
//! w-access-budgets): сообщения с одинаковыми кодом и текстом — одно, а места,
//! на которых оно встретилось, хранятся все, по одному на повтор. Обычный ответ
//! называет из них первые три различных, `--full` — каждое (см.
//! [`super::digest_view`]).
//!
//! Память растёт с журналом, а не быстрее него: место — это общий на файл
//! `Rc<str>` и два числа, то есть не больше полусотни байт на строку журнала, из
//! которой оно взято. Место хранится на каждый повтор, не на каждое различное
//! место: повтор того же места (одна ошибка на двух целях cargo) нужен, чтобы
//! счёт места сходился с `count`, а различные места считает вид, а не разбор.

use std::rc::Rc;

/// Место одного повтора сообщения: файл (общий у повторов), строка, столбец.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Spot {
    pub(crate) file: Rc<str>,
    pub(crate) line: usize,
    pub(crate) column: usize,
}

/// Различное сообщение компилятора; повторы того же кода и текста дают `count`.
#[derive(Debug)]
pub(crate) struct Msg {
    /// Код диагностики (`E0308`); у части сообщений кода нет.
    pub(crate) code: Option<String>,
    /// Первый главный спан: файл; пусто, когда журнал спана не назвал.
    pub(crate) file: String,
    pub(crate) line: usize,
    pub(crate) column: usize,
    /// Заголовок сообщения без префикса «error[…]»/«warning:».
    pub(crate) head: String,
    /// Сколько раз сообщение повторилось.
    pub(crate) count: usize,
    /// Места повторов, у которых журнал спан назвал, по порядку появления; первое
    /// из них — `file`, `line` и `column`. Повторов без места здесь нет, поэтому
    /// мест может быть меньше `count`.
    pub(crate) spots: Vec<Spot>,
}

impl Msg {
    /// Сообщение без места: его журнал спана не назвал.
    pub(crate) fn bare(code: Option<String>, head: String, count: usize) -> Msg {
        Msg {
            code,
            file: String::new(),
            line: 0,
            column: 0,
            head,
            count,
            spots: Vec::new(),
        }
    }

    /// Сообщение на месте; пустой файл — сообщение без места.
    pub(crate) fn at(code: Option<String>, spot: Option<Spot>, head: String) -> Msg {
        let mut msg = Msg::bare(code, head, 1);
        if let Some(spot) = spot {
            msg.file = spot.file.to_string();
            (msg.line, msg.column) = (spot.line, spot.column);
            msg.spots.push(spot);
        }
        msg
    }

    /// Складывает сообщение в список: то же (код, заголовок) — счётчиком, а место в
    /// ключ не входит. Места повторов копятся, первое названное — место записи.
    pub(crate) fn merge_into(sink: &mut Vec<Msg>, msg: Msg) {
        if let Some(known) = sink
            .iter_mut()
            .find(|known| known.code == msg.code && known.head == msg.head)
        {
            known.count += msg.count;
            if known.file.is_empty() {
                (known.file, known.line, known.column) = (msg.file, msg.line, msg.column);
            }
            known.spots.extend(msg.spots);
        } else {
            sink.push(msg);
        }
    }

    /// Различные места по порядку появления и сколько повторов пришлось на каждое.
    pub(crate) fn places(&self) -> Vec<(&Spot, usize)> {
        let mut seen: std::collections::HashMap<(&str, usize, usize), usize> =
            std::collections::HashMap::new();
        let mut places: Vec<(&Spot, usize)> = Vec::new();
        for spot in &self.spots {
            let key = (&*spot.file, spot.line, spot.column);
            if let Some(&at) = seen.get(&key) {
                places[at].1 += 1;
            } else {
                seen.insert(key, places.len());
                places.push((spot, 1));
            }
        }
        places
    }
}
