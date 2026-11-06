//! Перечень и чтение записей реестра: `ls`, `show`, `refs` и `find` —
//! ответы из дерева реестра, без обхода каталогов и текстового поиска.

use super::facts::{self, Edge, Reading};
use super::form::{cap_text, json_string, MAP_LIMIT};
use super::governed;
use super::registry_view::{Found, Refs, Show};
use super::{all_records, record_not_found, records, scan_args, Scan};
use crate::format::Format;
use crate::work::{refused, stage_text, usage, Context, Refusal};
use crate::{code, record, upgrade_steps};
use std::ffi::OsString;

/// Статус, заголовок и поля записи: у видов с полями (заявка, компонент,
/// правило) их читает [`facts`], у остальных статус даёт стадия работы по
/// журналу, закрытие среза по журналу или статус документа, а полей нет.
fn reading(context: &Context, kind: &str, id: &str, text: &str) -> Reading {
    let repo = &context.repo;
    facts::read(kind, text, &repo.root, &repo.config).unwrap_or_else(|| Reading {
        status: if kind == "work" {
            stage_text(context.journal.stage(id)).to_owned()
        } else if kind == "slice" {
            // Состояние среза — свёртка журнала, как у map: срезу нечем
            // ответить doc_status, и пробел расходился с картой (работа
            // w-1-1-0-slice-state).
            if context.journal.closed_slices.contains_key(id) {
                "closed".to_owned()
            } else {
                "open".to_owned()
            }
        } else {
            record::doc_status(text).unwrap_or_else(|| "-".to_owned())
        },
        title: record::title(text),
        fields: None,
    })
}

pub(super) fn ls(args: &[OsString]) -> Result<u8, Refusal> {
    let scan = scan_args(args, "ls <kind> [--status <status>] [--format json]")?;
    let kind = scan
        .position
        .ok_or_else(|| usage(code::USAGE, "ls <kind> [--status <status>] is required"))?;
    let Some((kind_name, dir)) = super::KINDS.iter().find(|(_, dir)| **dir == kind).copied() else {
        return Err(refused(
            code::KIND_UNKNOWN,
            format!(
                "unknown kind {kind}: expected one of {}",
                super::KINDS
                    .iter()
                    .map(|(_, dir)| *dir)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ));
    };
    let context = Context::open()?;
    let root = &context
        .repo
        .root
        .join(format!("{}/{}", context.repo.config.doc, dir));
    let mut entries: Vec<(String, String, String)> = Vec::new();
    for (id, text) in records(root) {
        let Reading { status, title, .. } = reading(&context, kind_name, &id, &text);
        let keep = scan
            .status
            .as_deref()
            .is_none_or(|wanted| status.eq_ignore_ascii_case(wanted));
        if keep {
            entries.push((id, status, title));
        }
    }
    match scan.format {
        Format::Xml => {
            return Err(usage(
                code::FORMAT_CHOICE,
                "xml is supported by map and where",
            ))
        }
        Format::Json => println!("{}", ls_json(kind_name, &entries)),
        Format::Text => print!("{}", cap_text(&ls_text(kind_name, &entries), MAP_LIMIT)),
    }
    Ok(0)
}

/// Перечень машинным форматом: усечение до сериализации — записи добавляются
/// до потолка MAP_LIMIT, и поле truncated соответствует усечению, называя
/// показанное и полное число (работа w-access-answers).
fn ls_json(kind_name: &str, records: &[(String, String, String)]) -> String {
    let mut out = String::from("{\"schema\": \"dacc-ls\", \"kind\": ");
    out.push_str(&json_string(kind_name));
    out.push_str(", \"records\": [");
    let total = records.len();
    let mut shown = 0;
    for (index, (id, status, title)) in records.iter().enumerate() {
        let entry = format!(
            "{}{{\"id\": {}, \"status\": {}, \"title\": {}}}",
            if index > 0 { ", " } else { "" },
            json_string(id),
            json_string(status),
            json_string(title)
        );
        if out.len() + entry.len() + 64 > MAP_LIMIT {
            break;
        }
        out.push_str(&entry);
        shown += 1;
    }
    out.push_str(&format!(
        "], \"shown\": {shown}, \"total\": {total}, \"truncated\": {}}}\n",
        shown < total
    ));
    out
}

/// Перечень текстом в порядке записей; потолок ответа держит cap_text.
fn ls_text(kind_name: &str, records: &[(String, String, String)]) -> String {
    if records.is_empty() {
        return format!("no records of kind {kind_name}\n");
    }
    let mut out = String::new();
    for (id, status, title) in records {
        out.push_str(&format!("{id}  {status}  {title}\n"));
    }
    out
}

pub(super) fn show(args: &[OsString]) -> Result<u8, Refusal> {
    const FORM: &str = "show <id> [--full] [--format json]";
    let scan = scan_args(args, FORM)?;
    let id = scan.position.clone().ok_or_else(|| {
        usage(
            code::USAGE,
            "show <id> [--full] [--format json] is required",
        )
    })?;
    // Вне репозитория (или при журнале, который не читается) реестра дерева нет: поставляемая
    // запись всё равно показывается, а прочее остаётся прежним отказом.
    let context = match Context::open() {
        Ok(context) => context,
        Err(refusal) => return shipped_or(&scan, &id, refusal),
    };
    for (kind_name, dir) in super::KINDS {
        for (record_id, text) in records(
            &context
                .repo
                .root
                .join(format!("{}/{}", context.repo.config.doc, dir)),
        ) {
            if record_id != id {
                continue;
            }
            let Reading {
                status,
                title,
                fields,
            } = reading(&context, kind_name, &id, &text);
            // Поля — добавка видов с полями; у остальных форма прежняя.
            let record = Show {
                kind: kind_name,
                id: &id,
                status: &status,
                title: &title,
                fields: fields.as_deref(),
                text: &text,
                source: None,
            };
            return print_show(&scan, &record);
        }
    }
    shipped_or(&scan, &id, record_not_found(&id))
}

/// Ответ `show` в формате запроса.
fn print_show(scan: &Scan, record: &Show<'_>) -> Result<u8, Refusal> {
    match scan.format {
        Format::Xml => {
            return Err(usage(
                code::FORMAT_CHOICE,
                "xml is supported by map and where",
            ))
        }
        Format::Json => println!("{}", record.json(scan.full)),
        Format::Text => print!("{}", record.text(scan.full)),
    }
    Ok(0)
}

/// Запись, которой нет в реестре дерева, но которую поставляет инструмент (шаг DACC): её
/// показ называет источник. Иначе — `refusal`, отказ, с которым `show` пришёл сюда.
fn shipped_or(scan: &Scan, id: &str, refusal: Refusal) -> Result<u8, Refusal> {
    let Some(text) = upgrade_steps::text_of(id) else {
        return Err(refusal);
    };
    let Reading { status, title, .. } = facts::upgrade(&text);
    let source = format!(
        "shipped with cargo-dacc {}, not a record of this tree",
        crate::version::tool_version()
    );
    let record = Show {
        kind: "upgrade",
        id,
        status: &status,
        title: &title,
        fields: None,
        text: &text,
        source: Some(&source),
    };
    print_show(scan, &record)
}

pub(super) fn refs(args: &[OsString]) -> Result<u8, Refusal> {
    let scan = scan_args(args, "refs <id> [--full] [--format json]")?;
    let id = scan.position.ok_or_else(|| {
        usage(
            code::USAGE,
            "refs <id> [--full] [--format json] is required",
        )
    })?;
    let context = Context::open()?;
    let entries = all_records(&context);
    let Some((kind, _, text)) = entries.iter().find(|(_, record_id, _)| *record_id == id) else {
        return Err(record_not_found(&id));
    };
    let ident = id.replace('-', "_");

    let mut outgoing: Vec<Edge> = Vec::new();
    for (module, target) in record::crate_refs(text) {
        if module == "anchor" {
            continue;
        }
        let slug = target.replace('_', "-");
        if slug != id
            && entries.iter().any(|(_, record_id, _)| *record_id == slug)
            && !outgoing.iter().any(|hit| hit.id == slug)
        {
            outgoing.push(Edge::named(&module, &slug));
        }
    }
    let mut incoming: Vec<Edge> = Vec::new();
    for (kind, record_id, record_text) in &entries {
        if *record_id != id
            && mentions(record_text, &format!("::{ident}"))
            && !incoming.iter().any(|hit| hit.id == *record_id)
        {
            incoming.push(Edge::named(kind, record_id));
        }
    }
    // Связи, которых текст записи не называет: член и правила компонента,
    // компоненты правила.
    let repo = &context.repo;
    let (more_out, more_in) = facts::links(kind, text, &entries, &repo.root, &repo.config);
    outgoing.extend(more_out);
    incoming.extend(more_in);

    let places = governed::places(&context, &id)?;

    let links = Refs {
        id: &id,
        outgoing: &outgoing,
        incoming: &incoming,
        places: &places,
    };
    match scan.format {
        Format::Xml => {
            return Err(usage(
                code::FORMAT_CHOICE,
                "xml is supported by map and where",
            ))
        }
        Format::Json => println!("{}", links.json(scan.full)),
        Format::Text => print!("{}", links.text(scan.full)),
    }
    Ok(0)
}

/// Вхождение в тексте записи без комментариев: упоминание в комментарии не
/// связывает записи (работа w-record-parsing-hardening).
fn mentions(text: &str, needle: &str) -> bool {
    record::strip_comments(text).contains(needle)
}

pub(super) fn find(args: &[OsString]) -> Result<u8, Refusal> {
    let scan = scan_args(args, "find <text> [--full] [--format json]")?;
    let query = scan
        .position
        .ok_or_else(|| {
            usage(
                code::USAGE,
                "find <text> [--full] [--format json] is required",
            )
        })?
        .to_lowercase();
    let context = Context::open()?;
    let mut matches: Vec<(String, String, String)> = Vec::new();
    let repo = &context.repo;
    for (kind, id, text) in all_records(&context) {
        // Заявке, компоненту и правилу заголовок даёт чтение полей.
        let title = facts::read(&kind, &text, &repo.root, &repo.config)
            .map_or_else(|| record::title(&text), |reading| reading.title);
        if id.to_lowercase().contains(&query)
            || title.to_lowercase().contains(&query)
            || text.to_lowercase().contains(&query)
        {
            matches.push((kind, id, title));
        }
    }
    let found = Found {
        query: &query,
        matches: &matches,
    };
    match scan.format {
        Format::Xml => {
            return Err(usage(
                code::FORMAT_CHOICE,
                "xml is supported by map and where",
            ))
        }
        Format::Json => println!("{}", found.json(scan.full)),
        Format::Text => print!("{}", found.text(scan.full)),
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Поле truncated перечня соответствует усечению: показанное и полное
    /// число названы явно, и потолок ответа держится.
    #[test]
    fn ls_truncation_is_truthful() {
        let records: Vec<(String, String, String)> = (0..400)
            .map(|index| {
                (
                    format!("w-{index:04}"),
                    "planned".to_owned(),
                    format!("Работа {index}"),
                )
            })
            .collect();
        let out = ls_json("work", &records);
        assert!(out.len() <= MAP_LIMIT + 64, "{}", out.len());
        assert!(out.contains("\"truncated\": true"), "{out}");
        assert!(out.contains("\"total\": 400"), "{out}");
        assert!(out.contains("w-0000"), "{out}");
        assert!(!out.contains("w-0399"), "{out}");
        let small = ls_json("work", &records[..1]);
        assert!(
            small.contains("\"shown\": 1, \"total\": 1, \"truncated\": false"),
            "{small}"
        );
    }
}
