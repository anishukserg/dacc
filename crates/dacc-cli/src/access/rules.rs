//! `cargo dacc rules [--format json]` — правила о форме дерева одной командой для любого раннера (работа
//! w-rules-command, заявка i-pilot-rules-run). Судит каждого члена рабочего пространства теми
//! же функциями, что шаги калитки `workspace`, `rules projections` и `rules`
//! (`gate::rules::judge_tree`): свежесть снимка и проекций, ёмкость долга, маркер пакета,
//! вердикт `dacc-rules`, пустая область правила. Не собирает
//! дерево и не выполняет прочих шагов. Перечень нарушений полный, по членам, без усечения
//! (`status` показывает по два), а отказ несёт код возврата 1 и код причины калитки.
//!
//! Меры графа (`BannedEdges`, `LintsInherited`, `Acyclic`, `BuildScripts`) эта команда, как и
//! шаг калитки, не судит: их судит скан реестра при его сборке. Вывод говорит об этом и
//! называет число таких правил, чтобы раннер не счёл граф проверенным.
//!
//! Вывод: человеку — перечень по членам, строка `note:` и вердикт последней строкой
//! (`RULES OK (N members checked)` или `RULES REFUSED: <причина> [<код>]`); с `--format json`
//! последняя строка — `dacc-outcome`, а перечень лежит в его `data.rules` объектом `dacc-rules`.

use super::scan_args;
use crate::format::{self, Format};
use crate::gate::rules::{judge_tree, Judgement, MemberLines, Ruling};
use crate::gate::Fail;
use crate::render::Report;
use crate::work::{usage, Refusal};
use crate::{code, git, outcome, version};
use std::ffi::OsString;
use std::path::Path;

const FORM: &str = "rules [--format json]";

/// Меры графа: их судит скан реестра при сборке, а не эта команда.
const GRAPH_MEASURES: &str = "BannedEdges, LintsInherited, Acyclic, BuildScripts";

pub(super) fn run(args: &[OsString]) -> Result<u8, Refusal> {
    let scan = scan_args(args, FORM)?;
    if scan.position.is_some() || scan.status.is_some() || scan.file.is_some() || scan.check {
        return Err(usage(code::USAGE, FORM));
    }
    if scan.format == Format::Xml {
        return Err(usage(
            code::FORMAT_CHOICE,
            "xml is supported by map and where",
        ));
    }
    let repo = git::Repo::discover(Path::new("."))
        .map_err(|problem| usage(problem.code, problem.reason))?;
    // Как калитка: вердикт инструмента не той версии, что закреплена в дереве, не вердикт.
    let judged = match version::drift(&repo.root) {
        Some(problem) => Err(Fail {
            step: problem,
            refusal: code::TOOL_VERSION_DRIFT,
            exit_code: 2,
        }),
        None => judge_tree(&repo.root, &repo.config),
    };
    let json = scan.format == Format::Json;
    Ok(match judged {
        Ok(Ruling::NotRun(line)) => not_run(&line, json),
        Ok(Ruling::Judged(judgement)) => judged_tree(&judgement, json),
        Err(fail) => refuse(&fail, json),
    })
}

/// У проверки нет предмета: вердикт OK, но слово «not run» в нём и `checked: false` в данных.
fn not_run(line: &str, json: bool) -> u8 {
    if !json {
        println!("{line}");
        println!("RULES OK (not run)");
    }
    let data = Data {
        checked: false,
        skipped: Some(line),
        members_checked: 0,
        violations: 0,
        broken: &[],
        graph_rules: 0,
        note: None,
    };
    outcome::data("rules", data.json());
    0
}

/// Дерево судимо: перечень нарушений по членам и вердикт.
fn judged_tree(judgement: &Judgement, json: bool) -> u8 {
    let listing = judgement.listing();
    let broken: Vec<_> = listing
        .iter()
        .filter(|(_, lines)| !lines.is_empty())
        .collect();
    let checked = judgement.members.len();
    let violations = judgement.errors().len();
    let note = graph_note(judgement.graph);
    let data = Data {
        checked: true,
        skipped: None,
        members_checked: checked,
        violations,
        broken: &broken,
        graph_rules: judgement.graph,
        note: Some(&note),
    };
    outcome::data("rules", data.json());
    if !json {
        for (member, lines) in &broken {
            let noun = if lines.len() == 1 {
                "violation"
            } else {
                "violations"
            };
            println!("{member}: {} {noun}", lines.len());
            for line in lines {
                println!("  {line}");
            }
        }
        println!("note: {note}");
    }
    if violations == 0 {
        if !json {
            let noun = if checked == 1 { "member" } else { "members" };
            println!("RULES OK ({checked} {noun} checked)");
        }
        return 0;
    }
    refuse(&judgement.refusal(), json)
}

/// Отказ: код причины и текст — те, что калитка называет в `GATE FAIL`. Человеку — исправление и
/// вердикт последней строкой; машине — исход `REFUSED` (его печатает `main`).
fn refuse(fail: &Fail, json: bool) -> u8 {
    outcome::refused(fail.refusal, &fail.step);
    if !json {
        print!(
            "{}",
            Report::new("RULES REFUSED", fail.refusal, &fail.step).text()
        );
    }
    fail.exit_code
}

/// Пояснение о мерах графа: сколько таких правил в проекции и что судит их не эта команда.
fn graph_note(graph: usize) -> String {
    let declared = match graph {
        0 => "no graph rules".to_owned(),
        1 => "1 graph rule".to_owned(),
        n => format!("{n} graph rules"),
    };
    format!(
        "{declared} declared; graph measures ({GRAPH_MEASURES}) are judged when the registry compiles, not here"
    )
}

/// Поля объекта `dacc-rules`, значения `data.rules` исхода.
struct Data<'a> {
    /// Правила судились (`false` — у проверки не было предмета).
    checked: bool,
    /// Почему не судились, когда `checked` ложно.
    skipped: Option<&'a str>,
    members_checked: usize,
    violations: usize,
    /// Члены (и рабочее пространство) с нарушениями и все их строки.
    broken: &'a [&'a MemberLines],
    graph_rules: usize,
    note: Option<&'a str>,
}

impl Data<'_> {
    fn json(&self) -> String {
        let members: Vec<String> = self
            .broken
            .iter()
            .map(|(member, lines)| {
                let lines: Vec<String> = lines.iter().map(|line| format::string(line)).collect();
                format!(
                    "{{\"member\":{},\"violations\":{},\"lines\":[{}]}}",
                    format::string(member),
                    lines.len(),
                    lines.join(",")
                )
            })
            .collect();
        format!(
            "{{\"schema\":\"dacc-rules\",\"ok\":{},\"checked\":{},\"skipped\":{},\"members_checked\":{},\"violations\":{},\"members\":[{}],\"graph_rules\":{},\"note\":{}}}",
            self.violations == 0,
            self.checked,
            outcome::optional(self.skipped),
            self.members_checked,
            self.violations,
            members.join(","),
            self.graph_rules,
            outcome::optional(self.note)
        )
    }
}
