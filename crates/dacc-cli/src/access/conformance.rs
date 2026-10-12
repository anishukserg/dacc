//! `cargo dacc conformance`: счётчик по подсистемам и требования уровней.

use super::form::{json_string, subsystems_in};
use super::report::reject_extra;
use super::{level_report, records, scan_args};
use crate::format::Format;
use crate::work::{usage, Context, Refusal};
use crate::{code, record};
use std::collections::BTreeMap;
use std::ffi::OsString;

/// `cargo dacc conformance [--format json]` — число решений и работ на каждую
/// подсистему таксономии; у подсистемы с записью `level!` — ещё требования
/// уровней L1–L4 с отметкой выполнения и причиной (решение 65).
pub(super) fn run(args: &[OsString]) -> Result<u8, Refusal> {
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
    // Требования объявленного уровня (решение 65): те же проверки, что судит
    // калитка; подсистема с объявлением попадает в отчёт и без решений и работ.
    let mut requirements = BTreeMap::new();
    for (sub, level) in &levels {
        if let Some(declared) = crate::level::Level::parse(level) {
            requirements.insert(
                sub.clone(),
                level_report::report(root, &context.repo.config, sub, declared),
            );
        }
    }
    let mut subsystems: Vec<String> = decisions
        .keys()
        .chain(works.keys())
        .chain(levels.keys())
        .cloned()
        .collect();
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
                    "{{\"name\": {}, \"level\": {}, \"decisions\": {}, \"works\": {}{}}}",
                    json_string(sub),
                    json_string(levels.get(sub).map(String::as_str).unwrap_or("-")),
                    decisions.get(sub).copied().unwrap_or(0),
                    works.get(sub).copied().unwrap_or(0),
                    requirements
                        .get(sub)
                        .map(level_report::Report::json)
                        .unwrap_or_default()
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
                for line in requirements
                    .get(sub)
                    .map(level_report::Report::text)
                    .unwrap_or_default()
                {
                    println!("{line}");
                }
            }
            Ok(0)
        }
    }
}
