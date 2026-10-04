//! `cargo dacc where --file <path> [--format json]` — что известно о месте
//! в коде: его разметка `#[doc_anchor]`, документы, ссылающиеся на неё, и
//! связанные работы.

use super::form::{json_string, xml_string};
use super::{records, scan_args, Work};
use crate::format::Format;
use crate::work::{stage_text, usage, Context, Record, Refusal};
use crate::{code, record};
use std::ffi::OsString;
use std::fs;

pub(super) fn run(args: &[OsString]) -> Result<u8, Refusal> {
    let scan = scan_args(args, "where --file <path> [--format json]")?;
    if scan.position.is_some() || scan.status.is_some() || scan.check {
        return Err(usage(code::USAGE, "where --file <path> [--format json]"));
    }
    let file = scan
        .file
        .ok_or_else(|| usage(code::USAGE, "where --file <path> is required"))?;
    let context = Context::open()?;
    let text =
        fs::read_to_string(context.repo.root.join(&file)).map_err(|_| refused_file(&file))?;

    // Разметка места — сама по себе ответ; без неё отдельная строка, а не
    // пустой успех (анти-вакуум).
    let anchors = anchors_in(&text);
    let mut documents = Vec::new();
    let mut subsystems: Vec<String> = Vec::new();
    let mut owners: Vec<String> = Vec::new();
    for (kind, dir) in super::KINDS {
        // Инварианты отвечаются отдельным разделом, а не общим перечнем документов.
        if *kind == "invariant" {
            continue;
        }
        for (id, record) in records(
            &context
                .repo
                .root
                .join(format!("{}/{}", context.repo.config.doc, dir)),
        ) {
            let clean = record::strip_comments(&record);
            let referenced = anchors.iter().any(|anchor| {
                clean.contains(&format!("[{anchor}]")) || clean.contains(&anchor_ident(anchor))
            });
            if referenced {
                let constraints = if *kind == "decision" {
                    record::field_text(&record, "constraints")
                        .map(|value| quoted_strings(&value))
                        .unwrap_or_default()
                } else {
                    Vec::new()
                };
                let subsystem_field = match *kind {
                    "decision" => Some("subsystems"),
                    "specification" => Some("target"),
                    _ => None,
                };
                if let Some(field) = subsystem_field {
                    if let Some(value) = record::field_text(&record, field) {
                        for sub in subsystems_in(&value) {
                            if !subsystems.contains(&sub) {
                                subsystems.push(sub);
                            }
                        }
                    }
                }
                if *kind == "decision" {
                    if let Some(value) = record::field_text(&record, "authors") {
                        for author in quoted_strings(&value) {
                            if !owners.contains(&author) {
                                owners.push(author);
                            }
                        }
                    }
                }
                documents.push(Document {
                    title: record::title(&record),
                    kind: (*kind).to_owned(),
                    id,
                    constraints,
                });
            }
        }
    }
    // Инварианты, которые держатся в этом месте: enforced_by называет якоря.
    let mut invariants = Vec::new();
    for (id, record) in records(
        &context
            .repo
            .root
            .join(format!("{}/invariant", context.repo.config.doc)),
    ) {
        let enforced = record::field_text(&record, "enforced_by").unwrap_or_default();
        if anchors
            .iter()
            .any(|anchor| enforced.contains(&anchor_ident(anchor)))
        {
            invariants.push(Invariant {
                id,
                statement: record::title(&record),
            });
        }
    }
    let mut works = Vec::new();
    for (id, text) in records(&context.repo.root.join(context.repo.config.work_dir())) {
        if references(&text, &documents, &anchors) {
            let parsed = Record::parse(&text);
            works.push(Work {
                state: stage_text(context.journal.stage(&id)).to_owned(),
                slice: parsed.slice,
                taxon: parsed.area,
                radius: parsed.radius,
                title: parsed.title,
                id,
            });
        }
    }

    match scan.format {
        Format::Json => println!(
            "{}",
            where_json(
                &file,
                &anchors,
                &subsystems,
                &owners,
                &documents,
                &invariants,
                &works
            )
        ),
        Format::Text => print!(
            "{}",
            where_text(
                &file,
                &anchors,
                &subsystems,
                &owners,
                &documents,
                &invariants,
                &works
            )
        ),
        Format::Xml => println!(
            "{}",
            where_xml(
                &file,
                &anchors,
                &subsystems,
                &owners,
                &documents,
                &invariants,
                &works
            )
        ),
    }
    Ok(0)
}

fn refused_file(file: &str) -> Refusal {
    crate::work::refused(code::FILE_NOT_READ, format!("file {file} cannot be read"))
}

/// Документ, ссылающийся на якорь места.
struct Document {
    id: String,
    kind: String,
    title: String,
    /// Запреты решения (`constraints`), если документ — решение.
    constraints: Vec<String>,
}

/// Инвариант, который держится в этом месте (`enforced_by`).
struct Invariant {
    id: String,
    statement: String,
}

/// Идентификаторы `doc_anchor(id = "…")` файла. Комментарий разметки не
/// несёт: снятие идёт до поиска, и `doc_anchor` в тексте документа не
/// выдаётся за якорь кода (работа w-access-answers).
fn anchors_in(text: &str) -> Vec<String> {
    let text = record::strip_comments(text);
    let mut out = Vec::new();
    let mut rest = text.as_str();
    while let Some(at) = rest.find("doc_anchor(") {
        let end = rest[at..]
            .find(")]")
            .map(|close| at + close)
            .unwrap_or(rest.len());
        let segment = &rest[at..end];
        if let Some(id_at) = segment.find("id = \"") {
            let after = &segment[id_at + 6..];
            if let Some(close) = after.find('"') {
                out.push(after[..close].to_owned());
            }
        }
        rest = &rest[end..];
    }
    out
}

/// Идентификатор якоря в ссылках Rust: `plan-ir` → `anchor::plan_ir`.
fn anchor_ident(anchor: &str) -> String {
    format!("anchor::{}", anchor.replace('-', "_"))
}

/// Имена подсистем из поля `subsystems: &[taxon!(Subsystem, X), …]`.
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

/// Строковые литералы списка `&["…", "…"]` (без вложенных кавычек и escape).
fn quoted_strings(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = value;
    while let Some(start) = rest.find('"') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('"') else { break };
        out.push(after[..end].to_owned());
        rest = &after[end + 1..];
    }
    out
}

/// Связь записи работ с документами и якорями: ищется по тексту без
/// комментариев — упоминание в комментарии не связывает записи (работа
/// w-record-parsing-hardening).
fn references(text: &str, documents: &[Document], anchors: &[String]) -> bool {
    let clean = record::strip_comments(text);
    documents
        .iter()
        .any(|document| clean.contains(&document.id.replace('-', "_")))
        || anchors
            .iter()
            .any(|anchor| clean.contains(&anchor_ident(anchor)))
}

const GATES: &[&str] = &["fmt", "clippy", "test", "doc", "msrv", "deny", "attacks"];

fn where_text(
    file: &str,
    anchors: &[String],
    subsystems: &[String],
    owners: &[String],
    documents: &[Document],
    invariants: &[Invariant],
    works: &[Work],
) -> String {
    if anchors.is_empty() {
        return format!("no doc_anchor markup in {file}\n");
    }
    let mut out = format!("file {file}\nanchors: {}\n", anchors.join(", "));
    if !subsystems.is_empty() {
        out.push_str(&format!("subsystems: {}\n", subsystems.join(", ")));
    }
    if !owners.is_empty() {
        out.push_str(&format!("owners: {}\n", owners.join(", ")));
    }
    out.push_str(&format!("gates: {}\n", GATES.join(", ")));
    if !documents.is_empty() {
        out.push_str("documents:\n");
        for document in documents {
            out.push_str(&format!(
                "  {} {} — {}\n",
                document.kind, document.id, document.title
            ));
            for constraint in &document.constraints {
                out.push_str(&format!("    - {constraint}\n"));
            }
        }
    }
    if !invariants.is_empty() {
        out.push_str("invariants:\n");
        for invariant in invariants {
            out.push_str(&format!("  {} — {}\n", invariant.id, invariant.statement));
        }
    }
    if !works.is_empty() {
        out.push_str("works:\n");
        for work in works {
            out.push_str(&format!(
                "  {} [{}] — {}\n",
                work.id, work.state, work.title
            ));
        }
    }
    out
}

fn where_json(
    file: &str,
    anchors: &[String],
    subsystems: &[String],
    owners: &[String],
    documents: &[Document],
    invariants: &[Invariant],
    works: &[Work],
) -> String {
    let mut out = format!(
        "{{\"schema\": \"dacc-where\", \"file\": {}, \"anchors\": [",
        json_string(file)
    );
    for (i, anchor) in anchors.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(&json_string(anchor));
    }
    out.push_str("], \"subsystems\": [");
    for (i, sub) in subsystems.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(&json_string(sub));
    }
    out.push_str("], \"owners\": [");
    for (i, owner) in owners.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(&json_string(owner));
    }
    out.push_str("], \"gates\": [");
    for (i, gate) in GATES.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(&json_string(gate));
    }
    out.push_str("], \"documents\": [");
    for (i, document) in documents.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(&format!(
            "{{\"kind\": {}, \"id\": {}, \"title\": {}, \"constraints\": [",
            json_string(&document.kind),
            json_string(&document.id),
            json_string(&document.title)
        ));
        for (j, constraint) in document.constraints.iter().enumerate() {
            if j > 0 {
                out.push_str(", ");
            }
            out.push_str(&json_string(constraint));
        }
        out.push_str("]}");
    }
    out.push_str("], \"invariants\": [");
    for (i, invariant) in invariants.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(&format!(
            "{{\"id\": {}, \"statement\": {}}}",
            json_string(&invariant.id),
            json_string(&invariant.statement)
        ));
    }
    out.push_str("], \"works\": [");
    for (i, work) in works.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(&format!(
            "{{\"id\": {}, \"state\": {}, \"title\": {}}}",
            json_string(&work.id),
            json_string(&work.state),
            json_string(&work.title)
        ));
    }
    out.push_str("]}\n");
    out
}

/// Ответ where версионированным контрактом XML.
fn where_xml(
    file: &str,
    anchors: &[String],
    subsystems: &[String],
    owners: &[String],
    documents: &[Document],
    invariants: &[Invariant],
    works: &[Work],
) -> String {
    let mut out = format!(
        "<where schema=\"dacc-where\" version=\"1\" file=\"{}\">\n",
        xml_string(file)
    );
    if anchors.is_empty() {
        out.push_str("  <no_markup/>\n</where>\n");
        return out;
    }
    for anchor in anchors {
        out.push_str(&format!("  <anchor id=\"{}\"/>\n", xml_string(anchor)));
    }
    for sub in subsystems {
        out.push_str(&format!("  <subsystem name=\"{}\"/>\n", xml_string(sub)));
    }
    for owner in owners {
        out.push_str(&format!("  <owner name=\"{}\"/>\n", xml_string(owner)));
    }
    for gate in GATES {
        out.push_str(&format!("  <gate name=\"{}\"/>\n", xml_string(gate)));
    }
    for document in documents {
        out.push_str(&format!(
            "  <document kind=\"{}\" id=\"{}\" title=\"{}\">\n",
            xml_string(&document.kind),
            xml_string(&document.id),
            xml_string(&document.title)
        ));
        for constraint in &document.constraints {
            out.push_str(&format!(
                "    <constraint text=\"{}\"/>\n",
                xml_string(constraint)
            ));
        }
        out.push_str("  </document>\n");
    }
    for invariant in invariants {
        out.push_str(&format!(
            "  <invariant id=\"{}\" statement=\"{}\"/>\n",
            xml_string(&invariant.id),
            xml_string(&invariant.statement)
        ));
    }
    for work in works {
        out.push_str(&format!(
            "  <work id=\"{}\" state=\"{}\" title=\"{}\"/>\n",
            xml_string(&work.id),
            xml_string(&work.state),
            xml_string(&work.title)
        ));
    }
    out.push_str("</where>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Разметка читается из кода: doc_anchor в комментарии — не якорь.
    #[test]
    fn where_ignores_comments_in_markup() {
        let text = "/// Пример: doc_anchor(id = \"fake-001\")\n#[doc_anchor(id = \"real-001\")]\npub struct S;\n";
        assert_eq!(anchors_in(text), vec!["real-001".to_owned()]);
    }

    /// Упоминание документа в комментарии работы — не связь (работа
    /// w-record-parsing-hardening).
    #[test]
    fn where_ignores_comments_in_references() {
        let documents = vec![Document {
            id: "s-001".to_owned(),
            kind: "slice".to_owned(),
            title: "Срез".to_owned(),
            constraints: Vec::new(),
        }];
        let commented = "work!(\"w-001\",\n    // ссылка на crate::slice::s_001 в комментарии\n    title: NonEmptyStr::new(\"Работа\"),\n);";
        assert!(!references(commented, &documents, &[]));
        let linked = "work!(\"w-001\",\n    slice: crate::slice::s_001,\n);";
        assert!(references(linked, &documents, &[]));
    }

    /// Имена подсистем извлекаются из поля `subsystems` и не дублируются.
    #[test]
    fn reads_subsystems_without_duplicates() {
        let value = "&[taxon!(Subsystem, Knowledge), taxon!(Subsystem, Work), taxon!(Subsystem, Knowledge)]";
        assert_eq!(
            subsystems_in(value),
            vec!["Knowledge".to_owned(), "Work".to_owned()]
        );
    }

    /// Строковые литералы списка читаются все, по порядку.
    #[test]
    fn reads_all_quoted_strings() {
        let value = "&[\"первый\", \"второй\"]";
        assert_eq!(
            quoted_strings(value),
            vec!["первый".to_owned(), "второй".to_owned()]
        );
    }
}
