//! `cargo dacc status [--format json]` — положение одним вызовом (ADR-2026-064,
//! работа w-status-command): работы и захваты в полёте, устаревшее, нарушения
//! правил, заявки у срока, снимки, ждущие проверки, срезы к закрытию и одна
//! следующая команда. Команда только читает и не дублирует проверки: свежесть
//! берётся у `emit`, правила — у калитки, грязный журнал — у транзакции
//! журнала, захваты — у `claims`, снимки — у `review_snapshot`.
//!
//! У дерева, чьё закрепление старше инструмента (ADR-2026-076, работа
//! w-tool-tree-compat), порождённые файлы ведёт версия закрепления: команда не
//! называет их устаревшими и не советует `emit`, а строкой `generated:` говорит,
//! чьё над ними слово, и называет обе версии.

mod intake;
mod review;
mod stale;

use super::form::{json_string, STATE_LIMIT};
use super::{limitation, records, scan_args};
use crate::format::Format;
use crate::work::{usage, Context, Refusal};
use crate::work_context::Record;
use crate::{claims, code};
use dacc_journal::Stage;
use stale::stale;
use std::ffi::OsString;

const FORM: &str = "status [--format json]";

/// Запас ответа на всё, кроме элементов списков: ключи JSON, заголовки
/// разделов, строки «and N more», `next` и вердикт.
const OVERHEAD: usize = 600;

/// Больше элементов одного раздела не показывается, сколько бы места ни было.
const MAX_SHOWN: usize = 6;

/// Предел длины одной строки ответа в знаках, кроме строки захвата чужой копии.
const LINE: usize = 160;

/// Элемент раздела в обоих видах ответа.
struct Item {
    text: String,
    json: String,
}

/// Строка не длиннее `LINE` знаков; усечение названо многоточием.
fn clip(text: &str) -> String {
    if text.chars().count() <= LINE {
        return text.to_owned();
    }
    let head: String = text.chars().take(LINE - 1).collect();
    format!("{head}…")
}

/// Объект JSON из пар «ключ — строка».
fn object(pairs: &[(&str, &str)]) -> String {
    let body: Vec<String> = pairs
        .iter()
        .map(|(key, value)| format!("{}: {}", json_string(key), json_string(value)))
        .collect();
    format!("{{{}}}", body.join(", "))
}

fn item(text: String, pairs: &[(&str, &str)]) -> Item {
    whole(&clip(&text), pairs)
}

/// Элемент с текстом как есть: строка, чья длинная часть и есть содержание.
/// Предел ответа держит `fit` по полной длине, а не усечение строки.
fn whole(text: &str, pairs: &[(&str, &str)]) -> Item {
    Item {
        text: format!("  {text}\n"),
        json: object(pairs),
    }
}

/// Правила: элементы по членам и пояснение, когда показывать нечего.
struct Rules {
    items: Vec<Item>,
    note: String,
    checked: bool,
    members: usize,
    violations: usize,
}

/// Работы плана; проект без каталога работ их не имеет — это не отказ.
fn plan_works(context: &Context) -> Result<Vec<(String, Record)>, Refusal> {
    if context
        .repo
        .root
        .join(context.repo.config.work_dir())
        .is_dir()
    {
        context.works()
    } else {
        Ok(Vec::new())
    }
}

/// Работы, начатые в этой копии, и захваты других копий; первая команда
/// приземления.
fn in_flight(context: &Context) -> Result<(Vec<Item>, Option<String>), Refusal> {
    let mut items = Vec::new();
    let mut land = None;
    for (id, _) in plan_works(context)? {
        if context.journal.stage(&id) != Stage::Started {
            continue;
        }
        let fix = format!("cargo dacc work land {id}");
        items.push(item(
            format!("{id} started here: {fix}"),
            &[
                ("id", &id),
                ("state", "started"),
                ("who", "this worktree"),
                ("fix", &fix),
            ],
        ));
        land.get_or_insert(fix);
    }
    for claim in claims::foreign(&context.repo) {
        // Путь рабочей копии и есть имя владельца: усечение стёрло бы его.
        items.push(whole(
            &format!("{} claimed by {}", claim.work, claim.worktree),
            &[
                ("id", &claim.work),
                ("state", "claimed"),
                ("who", &claim.worktree),
            ],
        ));
    }
    Ok((items, land))
}

/// Пояснение к разделу правил: «ok» только без нарушений; иначе число нарушений
/// и мест, где они найдены (члены с нарушениями и рабочее пространство).
fn rules_note(violations: usize, broken: usize, workspace: bool, checked: usize) -> String {
    if violations == 0 {
        return format!("ok ({checked} members checked)");
    }
    let noun = if violations == 1 {
        "violation"
    } else {
        "violations"
    };
    let members = if broken == 1 { "member" } else { "members" };
    let place = match (broken, workspace) {
        (0, _) => "the workspace".to_owned(),
        (_, false) => format!("{broken} {members}"),
        (_, true) => format!("{broken} {members} and the workspace"),
    };
    format!("{violations} {noun} in {place} ({checked} members checked)")
}

/// Нарушения правил по членам — вердикт калитки.
fn rules(context: &Context) -> Rules {
    let mut out = Rules {
        items: Vec::new(),
        note: String::new(),
        checked: false,
        members: 0,
        violations: 0,
    };
    match crate::gate::rules::member_violations(&context.repo.root, &context.repo.config) {
        Err(problem) => {
            out.note = clip(&format!("cannot be checked ({problem})"));
            out.items.push(item(
                format!("cannot be checked: {problem}"),
                &[("problem", &problem)],
            ));
        }
        Ok(None) => {
            "not checked (no rule projections or workspace snapshot)".clone_into(&mut out.note);
        }
        Ok(Some(judgement)) => {
            out.checked = true;
            out.members = judgement.members.len();
            // Члены, затем рабочее пространство: правило с пустой областью принадлежит ему.
            let listing = judgement.listing();
            for (member, lines) in listing.iter().filter(|(_, lines)| !lines.is_empty()) {
                out.violations += lines.len();
                let count = lines.len();
                let noun = if count == 1 {
                    "violation"
                } else {
                    "violations"
                };
                let mut text = format!("  {member}: {count} {noun}\n");
                for line in lines.iter().take(2) {
                    text.push_str(&format!("    {}\n", clip(line)));
                }
                if count > 2 {
                    text.push_str(&format!("    and {} more\n", count - 2));
                }
                let first: Vec<String> = lines
                    .iter()
                    .take(2)
                    .map(|l| json_string(&clip(l)))
                    .collect();
                let json = format!(
                    "{{\"member\": {}, \"violations\": {count}, \"first\": [{}]}}",
                    json_string(member),
                    first.join(", ")
                );
                out.items.push(Item { text, json });
            }
            // Рабочее пространство идёт в перечне после членов и членом не считается.
            let broken = judgement
                .members
                .iter()
                .filter(|(_, lines)| !lines.is_empty())
                .count();
            let workspace = listing.len() > judgement.members.len();
            out.note = rules_note(out.violations, broken, workspace, out.members);
        }
    }
    out
}

/// Срезы, все работы которых завершены и которые ещё не закрыты. Закрываемым
/// назван тот, что проходит проверки `slice close`; иначе названа причина
/// отказа, а команда закрытия не предлагается. Вторая часть — команда закрытия
/// первого закрываемого среза.
fn slices_ready(context: &Context) -> Result<(Vec<Item>, Option<String>), Refusal> {
    let works = plan_works(context)?;
    let dir = context.repo.root.join(context.repo.config.slice_dir());
    let (mut items, mut close) = (Vec::new(), None);
    for (id, _) in records(&dir) {
        if context.journal.closed_slices.contains_key(&id) {
            continue;
        }
        let own: Vec<_> = works
            .iter()
            .filter(|(_, work)| work.slice.as_deref() == Some(id.as_str()))
            .collect();
        let finished = own
            .iter()
            .all(|(n, _)| context.journal.stage(n).is_finished());
        if own.is_empty() || !finished {
            continue;
        }
        match crate::work_close::check_closable(context, &id, &id) {
            Ok(_) => {
                let fix = format!("cargo dacc slice close {id}");
                items.push(item(
                    format!("{id} all works finished: {fix}"),
                    &[("id", &id), ("state", "closable"), ("fix", &fix)],
                ));
                close.get_or_insert(fix);
            }
            Err(refusal) => items.push(item(
                format!("{id} not closable: {}", refusal.reason()),
                &[
                    ("id", &id),
                    ("state", "not closable"),
                    ("reason", refusal.reason()),
                ],
            )),
        }
    }
    Ok((items, close))
}

/// Сколько элементов раздела помещается: доля остатка бюджета на оставшиеся
/// разделы, первый элемент — если помещается в весь остаток.
fn fit(items: &[Item], budget: &mut usize, sections_left: usize) -> usize {
    let quota = *budget / sections_left.max(1);
    let (mut spent, mut shown) = (0, 0);
    for entry in items.iter().take(MAX_SHOWN) {
        let cost = entry.text.len().max(entry.json.len()) + 2;
        let fits = spent + cost <= quota || (shown == 0 && cost <= *budget);
        if !fits {
            break;
        }
        spent += cost;
        shown += 1;
    }
    *budget -= spent;
    shown
}

/// Раздел текстового ответа.
fn text_section(out: &mut String, title: &str, empty: &str, items: &[Item], shown: usize) {
    if items.is_empty() {
        out.push_str(&format!("{title}: {empty}\n"));
        return;
    }
    out.push_str(&format!("{title}:\n"));
    text_items(out, items, shown);
}

/// Показанные элементы раздела и строка «and N more» об усечённых.
fn text_items(out: &mut String, items: &[Item], shown: usize) {
    for entry in &items[..shown] {
        out.push_str(&entry.text);
    }
    if items.len() > shown {
        out.push_str(&format!("  and {} more\n", items.len() - shown));
    }
}

fn json_list(items: &[Item], shown: usize) -> String {
    let parts: Vec<&str> = items[..shown].iter().map(|e| e.json.as_str()).collect();
    format!("[{}]", parts.join(", "))
}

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
    let context = Context::open()?;
    let (flight, land) = in_flight(&context)?;
    let reviews = review::items(&context)?;
    let stale = stale(&context);
    let rules = rules(&context);
    let (debt_line, debt_json) =
        crate::gate::debt_capacity::status(&context.repo.root, &context.repo.config);
    let (slices, close) = slices_ready(&context)?;
    let (intakes, expired) = intake::items(&context.repo.root, &context.repo.config);
    let limitations = limitation::census(&context);
    let accepted = limitations.accepted;
    let unreadable = limitation::unreadable_json(&limitations.unreadable);

    // Приоритет следующего шага: исправить устаревшее, разобрать грязный
    // журнал, исправить нарушения правил (приземление их не пройдёт; калитка
    // называет их полным перечнем), приземлить начатое, закрыть готовый срез, взять работу.
    let next = stale
        .generated
        .clone()
        .or_else(|| stale.journal.clone())
        .or_else(|| (!rules.items.is_empty()).then(|| "cargo dacc gate".to_owned()))
        .or_else(|| (expired > 0).then(|| intake::FIX.to_owned()))
        .or(land)
        .or(close)
        .unwrap_or_else(|| "cargo dacc work next".to_owned());
    let total = flight.len()
        + reviews.len()
        + stale.items.len()
        + rules.items.len()
        + intakes.len()
        + slices.len();
    let verdict = if total == 0 {
        "STATUS OK (clean)".to_owned()
    } else {
        format!("STATUS OK ({total} items)")
    };

    let mut budget = STATE_LIMIT.saturating_sub(OVERHEAD);
    let shown = [
        fit(&flight, &mut budget, 6),
        fit(&reviews, &mut budget, 5),
        fit(&stale.items, &mut budget, 4),
        fit(&rules.items, &mut budget, 3),
        fit(&intakes, &mut budget, 2),
        fit(&slices, &mut budget, 1),
    ];
    if scan.format == Format::Json {
        let more = |all: usize, n: usize| all - n;
        // Ключ только у дерева старше инструмента: ответ прочих деревьев не меняется ни на байт.
        let pinned = stale.pinned.as_ref().map_or_else(String::new, |pinned| {
            format!(
                "\"generated\": {{\"led_by\": \"pin\", \"pin\": {}, \"tool\": {}}}, ",
                json_string(&pinned.tree),
                json_string(&pinned.tool)
            )
        });
        println!(
            "{{\"schema\": \"dacc-status\", \"in_flight\": {}, \"review_snapshots\": {}, \"stale\": {}, \"rules\": {{\"checked\": {}, \"note\": {}, \"members_checked\": {}, \"violations\": {}, \"members\": {}}}, \"debt\": {}, \"accepted_limitations\": {accepted}, {unreadable}\"intakes\": {}, \"slices_ready\": {}, \"more\": {{\"in_flight\": {}, \"review_snapshots\": {}, \"stale\": {}, \"rules\": {}, \"intakes\": {}, \"slices_ready\": {}}}, {pinned}\"next\": {}, \"items\": {total}, \"verdict\": {}}}",
            json_list(&flight, shown[0]),
            json_list(&reviews, shown[1]),
            json_list(&stale.items, shown[2]),
            rules.checked,
            json_string(&rules.note),
            rules.members,
            rules.violations,
            json_list(&rules.items, shown[3]),
            debt_json,
            json_list(&intakes, shown[4]),
            json_list(&slices, shown[5]),
            more(flight.len(), shown[0]),
            more(reviews.len(), shown[1]),
            more(stale.items.len(), shown[2]),
            more(rules.items.len(), shown[3]),
            more(intakes.len(), shown[4]),
            more(slices.len(), shown[5]),
            json_string(&next),
            json_string(&verdict),
        );
        return Ok(0);
    }
    let mut out = String::new();
    text_section(&mut out, "in flight", "none", &flight, shown[0]);
    text_section(&mut out, "review snapshots", "none", &reviews, shown[1]);
    text_section(&mut out, "stale", "none", &stale.items, shown[2]);
    if rules.violations > 0 {
        // Заголовок несёт итог, чтобы ответ не молчал о нарушениях при усечённом списке.
        out.push_str(&format!("rules: {}\n", rules.note));
        text_items(&mut out, &rules.items, shown[3]);
    } else {
        text_section(&mut out, "rules", &rules.note, &rules.items, shown[3]);
    }
    text_section(&mut out, "intakes", "none", &intakes, shown[4]);
    text_section(&mut out, "slices ready to close", "none", &slices, shown[5]);
    if let Some(line) = debt_line {
        out.push_str(&format!("{line}\n"));
    }
    // Строка только при принятых ограничениях: чистое дерево не шумит.
    if accepted > 0 {
        out.push_str(&limitation::status_line(accepted));
    }
    // Нечитаемые статусы названы, но пунктами не считаются и выход не меняют.
    if !limitations.unreadable.is_empty() {
        out.push_str(&limitation::unreadable_line(&limitations.unreadable));
    }
    // Строка только у дерева старше инструмента: порождённое ведёт версия закрепления.
    if let Some(pinned) = &stale.pinned {
        out.push_str(&format!(
            "generated: the generated files {}: not checked, not regenerated; raise the pin to hand them to the tool\n",
            pinned.follows()
        ));
    }
    out.push_str(&format!("next: {next}\n{verdict}\n"));
    print!("{out}");
    Ok(0)
}
