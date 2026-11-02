//! Машинный исход команды (ADR-2026-064, работа w-json-everywhere): с
//! `--format json` последняя строка стандартного вывода команды-исхода — один
//! объект `dacc-outcome`:
//!
//! ```text
//! {"schema":"dacc-outcome","command":"work land","ok":true,"verdict":"OK",
//!  "code":null,"reason":null,"fix":null,"next":"cargo dacc work next",
//!  "changed":["doc/journal.toml"],"data":{…}}
//! ```
//!
//! `verdict` — `OK`, `REFUSED` (законный отказ) или `FAIL` (шаг калитки упал
//! или команда сломалась). Команда не печатает исход сама: она записывает в
//! приёмник то, что знает, — отказ, следующий шаг, изменённые пути, данные, —
//! а `main` печатает объект после её возврата. Так текстовый вывод остаётся
//! прежним, а машинный строится из тех же записей. Приёмник — на поток:
//! процесс исполняет одну команду в одном потоке.

use crate::format::string;
use crate::{code, hint};
use std::cell::RefCell;

/// Вердикт отказа.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    /// Законный отказ: команда не исполнена, и агент знает причину.
    Refused,
    /// Сбой: шаг калитки упал или команда сломалась.
    Fail,
}

impl Kind {
    fn verdict(self) -> &'static str {
        match self {
            Kind::Refused => "REFUSED",
            Kind::Fail => "FAIL",
        }
    }
}

/// Отказ с исправлением из таблицы подсказок.
#[derive(Clone)]
struct Denial {
    kind: Kind,
    code: String,
    reason: String,
    fix: Option<String>,
}

/// Что команда сообщила о себе по ходу работы.
#[derive(Default, Clone)]
struct Sink {
    denial: Option<Denial>,
    next: Option<String>,
    changed: Vec<String>,
    /// Поля `data`: ключ и готовое JSON-значение; повторный ключ заменяет.
    data: Vec<(String, String)>,
}

thread_local! {
    static SINK: RefCell<Sink> = RefCell::new(Sink::default());
}

fn with<T>(act: impl FnOnce(&mut Sink) -> T) -> T {
    SINK.with(|sink| act(&mut sink.borrow_mut()))
}

/// Записывает законный отказ; исправление берётся по коду из таблицы подсказок.
pub(crate) fn refused(code: &str, reason: &str) {
    deny(Kind::Refused, code, reason);
}

/// Записывает сбой.
pub(crate) fn failed(code: &str, reason: &str) {
    deny(Kind::Fail, code, reason);
}

fn deny(kind: Kind, code: &str, reason: &str) {
    let fix = hint::fix(code, reason);
    with(|sink| {
        sink.denial = Some(Denial {
            kind,
            code: code.to_owned(),
            reason: reason.to_owned(),
            fix,
        });
    });
}

/// Следующая команда ритуала после успеха.
pub(crate) fn next(command: &str) {
    with(|sink| sink.next = Some(command.to_owned()));
}

/// Путь, который команда изменила, от корня репозитория.
pub(crate) fn changed(path: &str) {
    with(|sink| {
        if !sink.changed.iter().any(|known| known == path) {
            sink.changed.push(path.to_owned());
        }
    });
}

/// Поле `data`: `value` — готовое JSON-значение.
pub(crate) fn data(key: &str, value: String) {
    with(|sink| {
        sink.data.retain(|(known, _)| known != key);
        sink.data.push((key.to_owned(), value));
    });
}

/// Коммит создан: его хэш, пути и следующий шаг.
pub(crate) fn committed(sha: &str, paths: &[std::ffi::OsString], next_command: Option<&str>) {
    data("sha", string(sha));
    for path in paths {
        changed(&path.to_string_lossy());
    }
    if let Some(command) = next_command {
        next(command);
    }
}

/// `"x"` или `null`.
pub(crate) fn optional(value: Option<&str>) -> String {
    value.map_or_else(|| "null".to_owned(), string)
}

/// Сколько байт остаётся под значение ключа `key` данных, чтобы весь исход
/// команды `command` с кодом `exit` вместе с переводом строки, который печатает
/// `main`, уложился в `limit`: размер исхода без этого значения, но со всем, что
/// вокруг него, — отказом, прочими данными, именем ключа и разделителем. Читает
/// приёмник, не опустошая его: отказ и прочие данные должны быть записаны
/// раньше, значение — позже (потолок ответа, работа w-access-budgets).
pub(crate) fn headroom(command: &str, exit: u8, key: &str, limit: usize) -> usize {
    let mut probe = with(|sink| sink.clone());
    probe.data.retain(|(known, _)| known != key);
    probe.data.push((key.to_owned(), String::new()));
    limit.saturating_sub(render_sink(probe, command, exit).len() + 1)
}

/// Объект исхода: приёмник читается и опустошается. `exit` — код возврата
/// команды: ненулевой код без записанного отказа — сбой без названной причины.
pub(crate) fn render(command: &str, exit: u8) -> String {
    render_sink(with(std::mem::take), command, exit)
}

fn render_sink(sink: Sink, command: &str, exit: u8) -> String {
    let denial = match (sink.denial, exit) {
        (Some(denial), 1..) => Some(denial),
        (None, 1..) => Some(Denial {
            kind: Kind::Fail,
            code: code::COMMAND_FAILED.to_owned(),
            reason: format!("{command} ended with code {exit}; the cause is on stderr"),
            fix: None,
        }),
        (_, 0) => None,
    };
    let (verdict, code, reason, fix, next) = match &denial {
        Some(denial) => (
            denial.kind.verdict(),
            optional(Some(&denial.code)),
            optional(Some(&denial.reason)),
            optional(denial.fix.as_deref()),
            "null".to_owned(),
        ),
        None => (
            "OK",
            "null".to_owned(),
            "null".to_owned(),
            "null".to_owned(),
            optional(sink.next.as_deref()),
        ),
    };
    let changed: Vec<String> = sink.changed.iter().map(|path| string(path)).collect();
    let data: Vec<String> = sink
        .data
        .iter()
        .map(|(key, value)| format!("{}:{value}", string(key)))
        .collect();
    format!(
        "{{\"schema\":\"dacc-outcome\",\"command\":{},\"ok\":{},\"verdict\":\"{verdict}\",\"code\":{code},\"reason\":{reason},\"fix\":{fix},\"next\":{next},\"changed\":[{}],\"data\":{{{}}}}}",
        string(command),
        denial.is_none(),
        changed.join(","),
        data.join(",")
    )
}

/// Исход сбоя, когда команда упала паникой: приёмник не читается.
pub(crate) fn render_panic(command: &str, reason: &str) -> String {
    failed(code::COMMAND_FAILED, reason);
    render(command, 101)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Успех несёт следующий шаг, пути и данные; причина, код и исправление
    /// пусты. Приёмник после печати пуст.
    #[test]
    fn success_carries_next_changed_and_data() {
        changed("a.txt");
        changed("a.txt");
        data("sha", string("abc1234"));
        next("cargo dacc work next");
        assert_eq!(
            render("commit", 0),
            "{\"schema\":\"dacc-outcome\",\"command\":\"commit\",\"ok\":true,\"verdict\":\"OK\",\"code\":null,\"reason\":null,\"fix\":null,\"next\":\"cargo dacc work next\",\"changed\":[\"a.txt\"],\"data\":{\"sha\":\"abc1234\"}}"
        );
        assert_eq!(
            render("commit", 0),
            "{\"schema\":\"dacc-outcome\",\"command\":\"commit\",\"ok\":true,\"verdict\":\"OK\",\"code\":null,\"reason\":null,\"fix\":null,\"next\":null,\"changed\":[],\"data\":{}}"
        );
    }

    /// Места под значение ключа ровно столько, сколько остаётся от потолка за
    /// вычетом исхода без этого значения и перевода строки: объект, собранный из
    /// такого значения, укладывается в потолок до последнего байта.
    #[test]
    fn headroom_is_the_limit_minus_the_rest_of_the_outcome() {
        data("verb", string("check"));
        refused(code::DIRECTIVES_STALE, "AGENTS.md is stale");
        let room = headroom("run", 1, "digest", 1000);
        let value = "x".repeat(room);
        data("digest", format!("\"{}\"", &value[2..]));
        // Кавычки и два символа ушли в значение: итог ровно потолок без перевода строки.
        let line = render("run", 1);
        assert_eq!(line.len() + 1, 1000, "{line}");
        // Пробу не опустошает: приёмник читается и после неё.
        data("verb", string("check"));
        let _ = headroom("run", 0, "digest", 1000);
        assert!(render("run", 0).contains("\"verb\":\"check\""));
    }

    /// Отказ берёт исправление из таблицы подсказок и не несёт следующего шага.
    #[test]
    fn refusal_carries_code_reason_and_fix() {
        next("cargo dacc work next");
        refused(code::DIRECTIVES_STALE, "AGENTS.md is stale");
        assert_eq!(
            render("emit all", 1),
            "{\"schema\":\"dacc-outcome\",\"command\":\"emit all\",\"ok\":false,\"verdict\":\"REFUSED\",\"code\":\"directives-stale\",\"reason\":\"AGENTS.md is stale\",\"fix\":\"cargo dacc emit all, and name the regenerated file among the commit paths\",\"next\":null,\"changed\":[],\"data\":{}}"
        );
    }

    /// Ненулевой код без записанного отказа — сбой с кодом реестра.
    #[test]
    fn a_silent_failure_is_still_an_outcome() {
        let json = render("hooks install", 2);
        assert!(json.contains("\"verdict\":\"FAIL\""), "{json}");
        assert!(json.contains("\"code\":\"command-failed\""), "{json}");
    }
}
