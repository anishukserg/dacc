//! Отчёты слоя доступа: `board` — что в работе, `drift` — где документация
//! расходится с кодом, `conformance` — счётчик по подсистемам, `survey` —
//! обследование проекта.

use super::form::json_string;
use super::{records, scan_args, Scan};
use crate::format::Format;
use crate::work::{usage, Context, Refusal};
use crate::{code, record};
use dacc_journal::Stage;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::Path;

/// `cargo dacc board [--format json]` — что в работе прямо сейчас.
pub(super) fn board(args: &[OsString]) -> Result<u8, Refusal> {
    let scan = scan_args(args, "board [--format json]")?;
    reject_extra(&scan, "board [--format json]")?;
    let context = Context::open()?;
    let mut in_flight: Vec<(String, String, String)> = context
        .works()?
        .into_iter()
        .filter(|(id, _)| matches!(context.journal.stage(id), Stage::Started))
        .map(|(id, entry)| (id, entry.slice.unwrap_or_default(), entry.title))
        .collect();
    in_flight.sort();
    match scan.format {
        Format::Xml => Err(usage(
            code::FORMAT_CHOICE,
            "xml is supported by map and where",
        )),
        Format::Json => {
            let mut out = String::from("{\"schema\": \"dacc-board\", \"works\": [");
            for (i, (id, slice, title)) in in_flight.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(&format!(
                    "{{\"id\": {}, \"slice\": {}, \"title\": {}}}",
                    json_string(id),
                    json_string(slice),
                    json_string(title)
                ));
            }
            out.push_str("]}\n");
            println!("{out}");
            Ok(0)
        }
        Format::Text => {
            if in_flight.is_empty() {
                println!("nothing in flight");
            } else {
                for (id, slice, title) in &in_flight {
                    println!("{id} [{slice}] — {title}");
                }
            }
            Ok(0)
        }
    }
}

/// `cargo dacc drift [--format json]` — где документация расходится с кодом:
/// размеченные якоря, на которые не ссылается ни одна запись реестра.
pub(super) fn drift(args: &[OsString]) -> Result<u8, Refusal> {
    let scan = scan_args(args, "drift [--format json]")?;
    reject_extra(&scan, "drift [--format json]")?;
    let context = Context::open()?;
    let orphaned = orphaned_anchors(&context.repo.root, &context.repo.config.doc);

    match scan.format {
        Format::Xml => Err(usage(
            code::FORMAT_CHOICE,
            "xml is supported by map and where",
        )),
        Format::Json => {
            let mut out = String::from("{\"schema\": \"dacc-drift\", \"orphaned_anchors\": [");
            for (i, anchor) in orphaned.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(&json_string(anchor));
            }
            out.push_str("]}\n");
            println!("{out}");
            Ok(0)
        }
        Format::Text => {
            if orphaned.is_empty() {
                println!("no drift");
            } else {
                println!("orphaned anchors (no document references them):");
                for anchor in &orphaned {
                    println!("  {anchor}");
                }
            }
            Ok(0)
        }
    }
}

/// Счётчик drift-индекса (работа w-drift-index, гипотеза H1 решения 52):
/// размеченные якоря `doc_anchor`, на которые не ссылается ни одна запись
/// реестра. Тот же счётчик печатают `cargo dacc drift` и метрика
/// `cargo dacc metrics`.
pub(crate) fn orphaned_anchors(root: &Path, doc: &str) -> Vec<String> {
    let mut anchors = Vec::new();
    // Дрейф считает только код самого DACC (crates/), а не демо-пример
    // examples/: у примера собственный реестр examples/demo-doc, который
    // сверяется с ним при сборке (работа w-drift-scan-precision).
    collect_anchors(&root.join("crates"), &mut anchors);
    anchors.sort();
    anchors.dedup();

    let mut referenced: Vec<String> = Vec::new();
    for (_, dir) in super::KINDS {
        for (_, text) in records(&root.join(format!("{doc}/{dir}"))) {
            let clean = record::strip_comments(&text);
            for anchor in &anchors {
                let ident = anchor.replace('-', "_");
                if clean.contains(&format!("[{anchor}]"))
                    || clean.contains(&format!("anchor::{ident}"))
                {
                    referenced.push(anchor.clone());
                }
            }
        }
    }
    referenced.sort();
    referenced.dedup();
    anchors
        .into_iter()
        .filter(|anchor| !referenced.contains(anchor))
        .collect()
}

/// Собирает якоря `doc_anchor(id = "…")` из исходников каталога.
fn collect_anchors(dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_anchors(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            // Тестовые модули (*_tests.rs) не участвуют в drift-индексе: их
            // якоря-фикстуры в строковых литералах — не дрейф кода (работа
            // w-drift-scan-precision).
            let stem = path.file_stem().and_then(|n| n.to_str()).unwrap_or("");
            if stem.ends_with("_tests") {
                continue;
            }
            if let Ok(text) = fs::read_to_string(&path) {
                anchors_in(&text, out);
            }
        }
    }
}

/// Идентификаторы `doc_anchor(id = "…")` текста без комментариев.
fn anchors_in(text: &str, out: &mut Vec<String>) {
    let clean = record::strip_comments(text);
    let mut rest = clean.as_str();
    while let Some(at) = rest.find("doc_anchor(") {
        let end = rest[at..].find(")]").map_or(rest.len(), |close| at + close);
        let segment = &rest[at..end];
        if let Some(id_at) = segment.find("id = \"") {
            let after = &segment[id_at + 6..];
            if let Some(close) = after.find('"') {
                out.push(after[..close].to_owned());
            }
        }
        rest = &rest[end..];
    }
}

/// `cargo dacc conformance [--format json]` — число решений и работ на каждую
/// подсистему таксономии. Формальный уровень L0–L4 остаётся отдельным
/// механизмом объявления.
pub(super) fn conformance(args: &[OsString]) -> Result<u8, Refusal> {
    let scan = scan_args(args, "conformance [--format json]")?;
    reject_extra(&scan, "conformance [--format json]")?;
    let context = Context::open()?;
    let root = &context.repo.root;
    let doc = &context.repo.config.doc;

    let mut decisions = BTreeMap::<String, usize>::new();
    let mut works = BTreeMap::<String, usize>::new();
    for (_, text) in records(&root.join(format!("{doc}/adr"))) {
        for sub in subsystems_in(&record::field_text(&text, "subsystems").unwrap_or_default()) {
            *decisions.entry(sub.to_lowercase()).or_default() += 1;
        }
    }
    for (_, entry) in context.works()? {
        if let Some(area) = entry.area {
            *works.entry(area).or_default() += 1;
        }
    }
    let mut levels = BTreeMap::<String, String>::new();
    for (_, text) in records(&root.join(format!("{doc}/level"))) {
        if let Some(subs) = record::field_text(&text, "subsystem") {
            let level = record::field_text(&text, "level")
                .and_then(|value| value.rsplit("::").next().map(str::to_owned))
                .unwrap_or_else(|| "-".to_owned());
            for sub in subsystems_in(&subs) {
                levels.insert(sub.to_lowercase(), level.clone());
            }
        }
    }
    let mut subsystems: Vec<String> = decisions.keys().chain(works.keys()).cloned().collect();
    subsystems.sort();
    subsystems.dedup();

    match scan.format {
        Format::Xml => Err(usage(
            code::FORMAT_CHOICE,
            "xml is supported by map and where",
        )),
        Format::Json => {
            let mut out = String::from("{\"schema\": \"dacc-conformance\", \"subsystems\": [");
            for (i, sub) in subsystems.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(&format!(
                    "{{\"name\": {}, \"level\": {}, \"decisions\": {}, \"works\": {}}}",
                    json_string(sub),
                    json_string(levels.get(sub).map(String::as_str).unwrap_or("-")),
                    decisions.get(sub).copied().unwrap_or(0),
                    works.get(sub).copied().unwrap_or(0)
                ));
            }
            out.push_str("]}\n");
            println!("{out}");
            Ok(0)
        }
        Format::Text => {
            for sub in &subsystems {
                println!(
                    "{sub} [{}]: {} decisions, {} works",
                    levels.get(sub).map(String::as_str).unwrap_or("-"),
                    decisions.get(sub).copied().unwrap_or(0),
                    works.get(sub).copied().unwrap_or(0)
                );
            }
            Ok(0)
        }
    }
}

/// `cargo dacc survey [--emit <path>]` — обследование проекта: крейты,
/// исходники, якоря, bus-factor по вкладам и счётчики записей реестра.
/// Ничего не меняет.
pub(super) fn survey(args: &[OsString]) -> Result<u8, Refusal> {
    // `--emit <путь>` — объявленная справкой форма; позиционный путь остаётся
    // для совместимости (работа w-survey-emit-flag).
    let mut rest: Vec<OsString> = Vec::new();
    let mut words = args.iter();
    while let Some(word) = words.next() {
        if word == "--emit" {
            let path = words
                .next()
                .ok_or_else(|| usage(code::FLAG_NEEDS_VALUE, "--emit needs a path"))?;
            rest.push(path.clone());
        } else {
            rest.push(word.clone());
        }
    }
    let scan = scan_args(&rest, "survey [--emit <path>]")?;
    if scan.status.is_some() || scan.file.is_some() || scan.check {
        return Err(usage(code::USAGE, "survey [--emit <path>]"));
    }
    let context = Context::open()?;
    let root = &context.repo.root;
    let doc = &context.repo.config.doc;

    let mut crates = 0;
    let mut sources = 0;
    let mut anchors = Vec::new();
    for dir in ["crates", "examples"] {
        collect_survey(&root.join(dir), &mut crates, &mut sources, &mut anchors);
    }
    anchors.sort();
    anchors.dedup();
    let counts: Vec<(String, usize)> = super::KINDS
        .iter()
        .map(|(kind, dir)| {
            (
                (*kind).to_owned(),
                records(&root.join(format!("{doc}/{dir}"))).len(),
            )
        })
        .collect();
    let works = context.works()?.len();

    let graph = crate_deps(root);
    let text = format!(
        "crates: {crates}\nsources: {sources}\nanchors: {}\nbus-factor: {}\nworks: {works}\ndependencies:\n{}\nrecords:\n{}\n{}",
        anchors.len(),
        bus_factor(root),
        graph
            .iter()
            .map(|(name, deps)| {
                if deps.is_empty() {
                    format!("  {name}: (none)")
                } else {
                    format!("  {name}: {}", deps.join(", "))
                }
            })
            .collect::<Vec<_>>()
            .join("\n"),
        counts
            .iter()
            .map(|(kind, n)| format!("  {kind}: {n}"))
            .collect::<Vec<_>>()
            .join("\n"),
        subjects(&root.join(format!("{doc}/rule")))
    );

    if let Some(path) = scan.position {
        fs::write(root.join(&path), &text).map_err(|error| {
            usage(
                code::EVENT_NOT_WRITTEN,
                format!("{path} not written: {error}"),
            )
        })?;
        println!("SURVEY {path}");
    } else {
        println!("{text}");
    }
    Ok(0)
}

/// Команды без позиционного аргумента: отказ при лишнем аргументе.
/// Раздел предметов (решение 59): записи `rule!` судят только форму, шаги
/// калитки сосчитаны по предмету из той же таблицы, что и в `help`, а шаги о
/// форме названы отдельно — калитка исполняет их вне компилятора.
fn subjects(rule_dir: &Path) -> String {
    use crate::gate::steps::{count, form_outside_compiler, Subject};
    let mut out = format!(
        "subjects:\n  rule records (form): {}",
        records(rule_dir).len()
    );
    for subject in Subject::ALL {
        out.push_str(&format!(
            "\n  gate steps, {}: {}",
            subject.name(),
            count(subject)
        ));
    }
    out.push_str(&format!(
        "\n  form outside the compiler: {}",
        form_outside_compiler().join(", ")
    ));
    out
}

fn reject_extra(scan: &Scan, accepted: &str) -> Result<(), Refusal> {
    if scan.position.is_some() || scan.status.is_some() || scan.file.is_some() || scan.check {
        return Err(usage(code::USAGE, accepted.to_owned()));
    }
    Ok(())
}

/// Имена подсистем из поля `&[taxon!(Subsystem, X), …]`.
fn subsystems_in(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = value;
    let marker = "taxon!(Subsystem, ";
    while let Some(at) = rest.find(marker) {
        let after = &rest[at + marker.len()..];
        let Some(end) = after.find(')') else { break };
        let name = after[..end].trim().to_owned();
        if !name.is_empty() && !out.contains(&name) {
            out.push(name);
        }
        rest = &after[end + 1..];
    }
    out
}

/// Bus-factor по git-истории: наименьшее число авторов, держащих больше
/// половины коммитов, с именами. Без истории или без git — честный отказ,
/// а не ноль.
fn bus_factor(root: &Path) -> String {
    let Some(log) = crate::git::read(root, &["log", "--format=%an"]) else {
        return "n/a (no git history)".to_owned();
    };
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    let mut total = 0usize;
    for line in log.lines() {
        let name = line.trim();
        if name.is_empty() {
            continue;
        }
        *counts.entry(name.to_owned()).or_default() += 1;
        total += 1;
    }
    if total == 0 {
        return "n/a (no git history)".to_owned();
    }
    let mut by_commits: Vec<(usize, String)> = counts
        .into_iter()
        .map(|(name, commits)| (commits, name))
        .collect();
    by_commits.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let mut held = 0usize;
    let mut names = Vec::new();
    for (commits, name) in &by_commits {
        held += commits;
        names.push(name.clone());
        if held * 2 > total {
            break;
        }
    }
    format!(
        "{} of {} authors hold {}% ({})",
        names.len(),
        by_commits.len(),
        held * 100 / total,
        names.join(", ")
    )
}

/// Считает крейты, исходники и якоря каталога.
fn collect_survey(dir: &Path, crates: &mut usize, sources: &mut usize, anchors: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.join("Cargo.toml").is_file() {
                *crates += 1;
            }
            collect_survey(&path, crates, sources, anchors);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            *sources += 1;
            if let Ok(text) = fs::read_to_string(&path) {
                anchors_in(&text, anchors);
            }
        }
    }
}

/// Граф зависимостей крейтов: имя крейта и его dacc-* зависимости из Cargo.toml.
fn crate_deps(root: &Path) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(root.join("crates")) else {
        return out;
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    for name in names {
        let toml = root.join("crates").join(&name).join("Cargo.toml");
        if let Ok(text) = fs::read_to_string(&toml) {
            out.push((name, deps_of(&text)));
        }
    }
    out
}

/// Имена dacc-* зависимостей из секции `[dependencies]` манифеста.
fn deps_of(toml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let Some(section) = toml.split("[dependencies]").nth(1) else {
        return out;
    };
    for line in section.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            break;
        }
        if line.is_empty() {
            continue;
        }
        if let Some(name) = line.split('=').next().map(str::trim) {
            if name.starts_with("dacc-") {
                out.push(name.to_owned());
            }
        }
    }
    out
}
