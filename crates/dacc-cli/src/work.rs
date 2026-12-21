//! Команды работы и среза (решение 15): события журнала пишет инструмент, а не
//! человек руками, и сразу коммитит их по правилам коммитов.
//!
//! ```text
//! cargo dacc work start <w-slug> [--trailer <trailer>]…
//! cargo dacc work land <w-slug> [--commit <revision>] [--trailer <trailer>]…
//! cargo dacc work drop <w-slug> --reason <reason> [--trailer <trailer>]…
//! cargo dacc work state [<w-slug>] [--format json|text]
//! cargo dacc slice close <s-slug> [--trailer <trailer>]…
//! ```
//!
//! Незаконный переход, отсутствующая работа и приземление без доказательства
//! отвергаются до записи события. Последняя строка — вердикт команды commit или
//! `WORK REFUSED: <reason>`.
//!
//! Пути реестра и темы служебных коммитов — из настройки рабочего дерева
//! (решение 20): команда пишет событие в это дерево и по его правилам.
//!
//! Код возврата: 0 — событие записано и закоммичено или свёртка напечатана;
//! 1 — переход незаконен, нет доказательства или журнал не сворачивается;
//! 2 — неверные аргументы или окружение; прочие коды — коды команды commit
//! (5 — по путям нечего коммитить, в отличие от отказа команды с кодом 1).

use crate::code::{self, Code};
use crate::config;
use crate::format::{self, Format};
use crate::message_rules::work_line;
use dacc_journal::{time, Event, Kind, Stage, Subject};
use std::ffi::OsString;

pub use crate::work_context::Context;
pub(crate) use crate::work_context::Record;
pub(crate) use crate::work_journal::{
    ensure_no_drift, record_and_commit, record_and_commit_tailed, record_and_commit_under_lock,
};

use crate::work_close::close;
use crate::work_land::land;

/// Использование команды из таблицы команд: отказ и справка не расходятся.
pub(crate) fn usage_of(name: &str) -> String {
    crate::commands::find(name)
        .map_or_else(|| name.to_owned(), crate::commands::Command::usage_line)
}

/// `cargo dacc work …`.
pub fn run_work(args: &[OsString]) -> u8 {
    let format = format::scan(args);
    let outcome = words(args).and_then(|(words, trailers)| {
        match words
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .as_slice()
        {
            ["start", id] => start(id, &trailers),
            ["next"] => crate::work_next::next(format),
            ["land", id, rest @ ..] => land(id, rest, &trailers),
            ["done", id, rest @ ..] => crate::work_done::done(id, rest, &trailers),
            ["drop", id, "--reason", reason] => abandon(id, reason, &trailers),
            ["state"] => state(None, format),
            ["state", id] => state(Some(id), format),
            ["new", tail @ ..] => {
                let args: Vec<String> = tail.iter().map(|word| (*word).to_owned()).collect();
                crate::work_new::work_new(&args, format)
            }
            _ => Err(usage(code::USAGE, usage_of("work"))),
        }
    });
    crate::access::finish_json(format, outcome)
}

/// `cargo dacc slice …`.
pub fn run_slice(args: &[OsString]) -> u8 {
    let format = format::scan(args);
    let outcome = words(args).and_then(|(words, trailers)| {
        match words
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .as_slice()
        {
            ["close", id] => close(id, &trailers),
            _ => Err(usage(code::USAGE, usage_of("slice"))),
        }
    });
    crate::access::finish_json(format, outcome)
}

/// Отказ команды: код возврата, стабильный код причины и текст.
#[derive(Debug)]
pub struct Refusal {
    exit_code: u8,
    code: Code,
    reason: String,
    /// Строки вывода git, относящиеся к причине; печатаются перед вердиктом.
    lines: Vec<String>,
}

impl Refusal {
    /// Отказ с строками причины от git.
    pub(crate) fn with_lines(mut self, lines: Vec<String>) -> Self {
        self.lines = lines;
        self
    }

    /// Строки вывода git, относящиеся к причине; пусто, если их нет.
    pub(crate) fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Код причины отказа — машинный контракт (решение 22).
    pub(crate) fn code(&self) -> Code {
        self.code
    }

    /// Причина отказа человеческим текстом.
    pub(crate) fn reason(&self) -> &str {
        &self.reason
    }

    /// Код возврата процесса.
    pub(crate) fn exit_code(&self) -> u8 {
        self.exit_code
    }
}

pub fn refused(refusal: Code, reason: impl Into<String>) -> Refusal {
    Refusal {
        exit_code: 1,
        code: refusal,
        reason: reason.into(),
        lines: Vec::new(),
    }
}

pub fn usage(refusal: Code, reason: impl Into<String>) -> Refusal {
    Refusal {
        exit_code: 2,
        code: refusal,
        reason: reason.into(),
        lines: Vec::new(),
    }
}

pub(crate) fn finish(outcome: Result<u8, Refusal>) -> u8 {
    match outcome {
        Ok(code) => code,
        Err(refusal) => {
            crate::outcome::refused(refusal.code, &refusal.reason);
            print!(
                "{}",
                crate::render::Report::new("WORK REFUSED", refusal.code, &refusal.reason)
                    .evidence(&refusal.lines)
                    .text()
            );
            refusal.exit_code
        }
    }
}

pub(crate) use crate::work_args::words;

fn start(id: &str, _trailers: &[String]) -> Result<u8, Refusal> {
    let context = Context::open()?;
    let number = work_number(id)?;
    let work = context.work(id)?;
    let stage = context.journal.stage(&number);
    if stage != Stage::Planned {
        return Err(refused(
            code::WORK_STAGE,
            format!("work {id} is already {}", stage_text(stage)),
        ));
    }
    if let Some(slice) = &work.slice {
        if let Some(file) = context.journal.closed_slices.get(slice) {
            return Err(refused(
                code::SLICE_ALREADY_CLOSED,
                format!("slice {slice} of work {id} is closed by event {file}"),
            ));
        }
    }
    // Решение 42: событие started пишется командой work land вместе с gate и
    // landed, а не отдельным коммитом. Команда start только проверяет, что
    // работа запланирована и её срез открыт.
    println!("work {id} is planned; it will be recorded when it lands");
    Ok(0)
}

fn abandon(id: &str, reason: &str, trailers: &[String]) -> Result<u8, Refusal> {
    if reason.trim().is_empty() {
        return Err(usage(
            code::REASON_REQUIRED,
            "a non-empty reason is required: --reason <reason>",
        ));
    }
    let context = Context::open_for_write()?;
    let number = work_number(id)?;
    let work = context.own_work(id)?;
    let stage = context.journal.stage(&number);
    if stage.is_finished() {
        return Err(refused(
            code::WORK_STAGE,
            format!("work {id} is already {}", stage_text(stage)),
        ));
    }
    let area = work.area(id)?;
    let event = Event::new(
        Subject::Work(number),
        time::now(),
        Kind::Abandoned {
            reason: reason.trim().to_owned(),
        },
    );
    let message = message(
        &config::fill(&context.repo.config.subject_abandoned, area, id),
        &format!("{}\nReason: {}", work.title, reason.trim()),
        &work_line(id),
        trailers,
    );
    crate::claims::record(&context.repo, id, vec![event], &message)
}

fn state(id: Option<&str>, format: Format) -> Result<u8, Refusal> {
    let context = Context::open_reading()?;
    let selected = id.map(work_number).transpose()?;
    let works = context.works()?;
    if let (Some(id), Some(number)) = (id, selected.as_ref()) {
        if !works.iter().any(|(n, _)| n == number) {
            return Err(refused(
                code::WORK_NOT_IN_PLAN,
                format!(
                    "{id} is not in the plan: no file {}/{id}.rs",
                    context.repo.config.work_dir()
                ),
            ));
        }
    }
    let filtered: Vec<&(String, Record)> = works
        .iter()
        .filter(|(n, _)| selected.as_ref().is_none_or(|selected| selected == n))
        .collect();
    match format {
        Format::Xml => {
            return Err(usage(
                code::FORMAT_CHOICE,
                "xml is supported by map and where",
            ))
        }
        Format::Text => {
            for (number, work) in filtered {
                let slice = work.slice.clone().unwrap_or_else(|| "s????".to_owned());
                let by = context
                    .journal
                    .landed_by
                    .get(number)
                    .map_or_else(String::new, |profile| format!("  (landed by {profile})"));
                println!(
                    "{number}  {:<22}  {slice}  {}{by}",
                    stage_text(context.journal.stage(number)),
                    work.title
                );
            }
            if selected.is_none() {
                let closed: Vec<String> = context.journal.closed_slices.keys().cloned().collect();
                if closed.is_empty() {
                    println!("no closed slices");
                } else {
                    println!("closed slices: {}", closed.join(", "));
                }
            }
        }
        Format::Json => {
            let works_json: Vec<String> = filtered
                .into_iter()
                .map(|(number, work)| {
                    let slice = work.slice.clone().unwrap_or_else(|| "s????".to_owned());
                    let landed_by = context
                        .journal
                        .landed_by
                        .get(number)
                        .map_or_else(|| "null".to_owned(), |profile| format::string(profile));
                    format!(
                        "{{\"id\":{},\"state\":{},\"slice\":{},\"title\":{},\"landed_by\":{landed_by}}}",
                        format::string(number),
                        format::string(stage_text(context.journal.stage(number))),
                        format::string(&slice),
                        format::string(&work.title)
                    )
                })
                .collect();
            let mut out = format!("{{\"works\":[{}]", works_json.join(","));
            if selected.is_none() {
                let closed: Vec<String> = context.journal.closed_slices.keys().cloned().collect();
                out.push_str(",\"closed_slices\":[");
                out.push_str(
                    &closed
                        .iter()
                        .map(|slice| format::string(slice))
                        .collect::<Vec<_>>()
                        .join(","),
                );
                out.push(']');
            }
            out.push('}');
            // Ответ состояния — данные исхода: последней строкой идёт исход.
            crate::outcome::data("state", out);
        }
    }
    Ok(0)
}

/// Номер работы из `w-slug`.
pub(crate) fn work_number(id: &str) -> Result<String, Refusal> {
    match Subject::parse(id) {
        Some(Subject::Work(number)) => Ok(number),
        _ => Err(usage(
            code::NOT_WORK_ID,
            format!("{id} is not a work id of the form w-fix-gitignore"),
        )),
    }
}

/// Тексты стадий в порядке автомата — единственный источник текста стадии:
/// ответы слоя доступа и счётчики перечисляют стадии отсюда, и пропущенная
/// стадия видна тестом (работа w-access-answers).
pub(crate) const STAGE_TEXTS: [&str; 5] = [
    "planned",
    "started",
    "landed",
    "landed from history",
    "abandoned",
];

pub(crate) fn stage_text(stage: Stage) -> &'static str {
    STAGE_TEXTS[crate::metrics::stage_index(stage)]
}

pub(crate) fn short(hash: &str) -> &str {
    hash.get(..12).unwrap_or(hash)
}

/// Сообщение коммита события: тема, тело, трейлер основания и добавленные
/// трейлеры.
pub(crate) fn message(subject: &str, body: &str, basis: &str, trailers: &[String]) -> String {
    let mut text = format!("{subject}\n\n{body}\n\n{basis}\n");
    for trailer in trailers {
        text.push_str(trailer);
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Тексты стадий — полный перечень автомата, и stage_text берёт их отсюда.
    #[test]
    fn stage_texts_cover_every_stage() {
        for stage in [
            Stage::Planned,
            Stage::Started,
            Stage::Landed,
            Stage::LandedFromHistory,
            Stage::Abandoned,
        ] {
            assert_eq!(
                stage_text(stage),
                STAGE_TEXTS[crate::metrics::stage_index(stage)]
            );
        }
    }
}
