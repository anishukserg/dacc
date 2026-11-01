//! Сводки слоя доступа: `brief` — постоянное, `state` — изменяющееся за день.

use super::form::{fit, json_string, limit, STATE_LIMIT};
use super::{records, scan_args};
use crate::format::Format;
use crate::work::{stage_text, usage, Context, Refusal};
use crate::{code, record};
use std::ffi::OsString;

/// Постоянная сводка: направления, открытые срезы и открытые работы.
struct Brief {
    thrusts: Vec<(String, String)>,
    open_slices: Vec<(String, String)>,
    open_works: Vec<(String, String, String)>,
}

impl Brief {
    /// Сколько записей в сводке: единица усечения (`shown` и `total`).
    fn total(&self) -> usize {
        self.thrusts.len() + self.open_slices.len() + self.open_works.len()
    }

    /// Сколько записей каждого раздела вошло в первые `shown` записей сводки:
    /// направления, затем срезы, затем работы — как в ответе.
    fn split(&self, shown: usize) -> (usize, usize, usize) {
        let thrusts = shown.min(self.thrusts.len());
        let slices = (shown - thrusts).min(self.open_slices.len());
        (thrusts, slices, shown - thrusts - slices)
    }

    /// Текст: разделы по порядку, пустой раздел молчит, а работы без записей
    /// названы прямо. Усечённая сводка называет, как получить остальное.
    fn text(&self, full: bool) -> String {
        fit(self.total(), limit(full), |cut| {
            let (thrusts, slices, works) = self.split(cut.shown);
            let mut out = String::new();
            if thrusts > 0 {
                out.push_str("thrusts:\n");
                for (id, title) in &self.thrusts[..thrusts] {
                    out.push_str(&format!("  {id} — {title}\n"));
                }
            }
            if slices > 0 {
                out.push_str("open slices:\n");
                for (id, title) in &self.open_slices[..slices] {
                    out.push_str(&format!("  {id} — {title}\n"));
                }
            }
            if self.open_works.is_empty() {
                out.push_str("no open works\n");
            } else if works > 0 {
                out.push_str("open works:\n");
                for (id, state, title) in &self.open_works[..works] {
                    out.push_str(&format!("  {id} [{state}] — {title}\n"));
                }
            }
            if cut.truncated() {
                out.push_str(&format!(
                    "shown {} of {} entries; the rest: cargo dacc brief --full\n",
                    cut.shown, cut.total
                ));
            }
            out
        })
    }

    /// Машинный ответ; последний байт — перевод строки, как у прежнего.
    fn json(&self, full: bool) -> String {
        fit(self.total(), limit(full).saturating_sub(1), |cut| {
            let (thrusts, slices, works) = self.split(cut.shown);
            let pair = |(id, title): &(String, String)| {
                format!(
                    "{{\"id\": {}, \"title\": {}}}",
                    json_string(id),
                    json_string(title)
                )
            };
            let thrusts: Vec<String> = self.thrusts[..thrusts].iter().map(pair).collect();
            let slices: Vec<String> = self.open_slices[..slices].iter().map(pair).collect();
            let works: Vec<String> = self.open_works[..works]
                .iter()
                .map(|(id, state, title)| {
                    format!(
                        "{{\"id\": {}, \"state\": {}, \"title\": {}}}",
                        json_string(id),
                        json_string(state),
                        json_string(title)
                    )
                })
                .collect();
            format!(
                "{{\"schema\": \"dacc-brief\", \"thrusts\": [{}], \"open_slices\": [{}], \"open_works\": [{}], {}}}\n",
                thrusts.join(", "),
                slices.join(", "),
                works.join(", "),
                cut.json()
            )
        })
    }
}

pub(super) fn brief(args: &[OsString]) -> Result<u8, Refusal> {
    const FORM: &str = "brief [--full] [--format json]";
    let scan = scan_args(args, FORM)?;
    if scan.position.is_some() || scan.status.is_some() || scan.file.is_some() || scan.check {
        return Err(usage(code::USAGE, FORM));
    }
    let context = Context::open()?;
    let root = &context.repo.root;
    let doc = &context.repo.config.doc;

    let thrusts: Vec<(String, String)> = records(&root.join(format!("{doc}/thrust")))
        .into_iter()
        .map(|(id, text)| (id, record::title(&text)))
        .collect();
    let open_slices: Vec<(String, String)> = records(&root.join(context.repo.config.slice_dir()))
        .into_iter()
        .filter(|(id, _)| !context.journal.closed_slices.contains_key(id))
        .map(|(id, text)| (id, record::title(&text)))
        .collect();
    let open_works: Vec<(String, String, String)> = context
        .works()?
        .into_iter()
        .filter(|(id, _)| !context.journal.stage(id).is_finished())
        .map(|(id, entry)| {
            let state = stage_text(context.journal.stage(&id)).to_owned();
            (id, state, entry.title)
        })
        .collect();
    let brief = Brief {
        thrusts,
        open_slices,
        open_works,
    };

    match scan.format {
        Format::Xml => {
            return Err(usage(
                code::FORMAT_CHOICE,
                "xml is supported by map and where",
            ))
        }
        Format::Json => println!("{}", brief.json(scan.full)),
        Format::Text => print!("{}", brief.text(scan.full)),
    }
    Ok(0)
}

pub(super) fn state(args: &[OsString]) -> Result<u8, Refusal> {
    let scan = scan_args(args, "state [--format json]")?;
    if scan.position.is_some() || scan.status.is_some() || scan.file.is_some() || scan.check {
        return Err(usage(code::USAGE, "state [--format json]"));
    }
    let context = Context::open()?;
    let root = &context.repo.root;
    let config = &context.repo.config;

    // Изменяющееся за день — события с датой сегодняшнего дня (UTC) и
    // открытая работа, чьи состояния меняются каждый день.
    let now = dacc_journal::time::now();
    let today = now.get(..10).unwrap_or("").to_owned();
    let mut events = Vec::new();
    let file = root.join(config.journal_file());
    let dir = root.join(config.journal_dir());
    if let Ok((file_events, _)) = dacc_journal::read_file(&file) {
        events.extend(file_events);
    }
    if dir.is_dir() {
        if let Ok((dir_events, _)) = dacc_journal::read_dir(&dir) {
            events.extend(dir_events);
        }
    }
    let day: Vec<String> = events
        .iter()
        .filter(|event| event.at.starts_with(&today))
        .map(|event| format!("{} {} {}", event.at, event.kind.name(), event.subject.id()))
        .collect();
    let open: Vec<String> = context
        .works()?
        .into_iter()
        .filter(|(id, _)| !context.journal.stage(id).is_finished())
        .map(|(id, entry)| {
            format!(
                "{id} [{}] {}",
                stage_text(context.journal.stage(&id)),
                entry.title
            )
        })
        .collect();

    let mut lines: Vec<String> = Vec::new();
    lines.push(format!("date {today}"));
    lines.extend(day.iter().cloned());
    lines.push("open works:".to_owned());
    lines.extend(open.iter().cloned());

    match scan.format {
        Format::Xml => {
            return Err(usage(
                code::FORMAT_CHOICE,
                "xml is supported by map and where",
            ))
        }
        Format::Json => {
            let total = lines.len();
            let mut out = format!(
                "{{\"schema\": \"dacc-state\", \"date\": {}, \"lines\": [",
                json_string(&today)
            );
            let mut shown = 0;
            for (i, line) in lines.iter().enumerate() {
                let entry = format!("{}{}", if i > 0 { ", " } else { "" }, json_string(line));
                if out.len() + entry.len() + 64 > STATE_LIMIT {
                    out.push_str(&format!(
                        "], \"truncated\": true, \"shown\": {shown}, \"total\": {total}}}\n"
                    ));
                    println!("{out}");
                    return Ok(0);
                }
                out.push_str(&entry);
                shown += 1;
            }
            out.push_str(&format!(
                "], \"truncated\": false, \"shown\": {shown}, \"total\": {total}}}\n"
            ));
            println!("{out}");
        }
        Format::Text => {
            let total = lines.len();
            let mut out = String::new();
            for (index, line) in lines.iter().enumerate() {
                if out.len() + line.len() + 64 > STATE_LIMIT {
                    out.push_str(&format!("truncated: {index} of {total} lines\n"));
                    print!("{out}");
                    return Ok(0);
                }
                out.push_str(line);
                out.push('\n');
            }
            print!("{out}");
        }
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::form::ACCESS_LIMIT;

    /// Машинный ответ brief печатается с лишним переводом строки: он укладывается
    /// в потолок вместе с ним при любом остатке длины первой записи по модулю
    /// размера работы.
    #[test]
    fn the_printed_answer_is_within_the_ceiling_at_every_residue() {
        for pad in 1..120 {
            let brief = Brief {
                thrusts: vec![("t-1".to_owned(), "т".repeat(pad))],
                open_slices: Vec::new(),
                open_works: (0..3000)
                    .map(|i| (format!("w-{i:05}"), "planned".to_owned(), "t".to_owned()))
                    .collect(),
            };
            assert!(brief.json(false).len() < ACCESS_LIMIT, "json {pad}");
            assert!(brief.text(false).len() <= ACCESS_LIMIT, "text {pad}");
        }
    }
}
