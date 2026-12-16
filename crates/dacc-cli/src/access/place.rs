//! `cargo dacc where --file <path> [--format json]` — что известно о месте
//! в коде: его разметка `#[doc_anchor]`, документы, ссылающиеся на неё, и
//! связанные работы.

use super::form::{quoted_strings, subsystems_in};
use super::locate::locate;
use super::place_view::{Document, Invariant, Place};
use super::{records, scan_args, Work};
use crate::format::Format;
use crate::work::{stage_text, usage, Context, Record, Refusal};
use crate::{code, record};
use std::ffi::OsString;
use std::fs;

pub(super) fn run(args: &[OsString]) -> Result<u8, Refusal> {
    const FORM: &str = "where --file <path> [--full] [--format json]";
    let scan = scan_args(args, FORM)?;
    if scan.position.is_some() || scan.status.is_some() || scan.check {
        return Err(usage(code::USAGE, FORM));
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
    let Cited {
        documents,
        mut subsystems,
        owners,
    } = cited(&context, &anchors);
    let invariants = held_invariants(&context, &anchors);
    let works = referencing_works(&context, &documents, &anchors);

    // Компонент места из реестра: его подсистема идёт первой.
    let locus = locate(&context.repo.root, &context.repo.config, &file);
    locus.lead(&mut subsystems);

    // Допуск исполнителя (срез s-executor-admission): радиус места из
    // активных работ сверяется с правами профиля из DACC_EXECUTOR.
    let doc = context.repo.root.join(&context.repo.config.doc);
    let admission = match super::admission::rights_in_force(&context.repo, "HEAD") {
        Ok(records) => super::admission::verdict(&doc, records, &works),
        Err(refusal) => super::admission::denied(refusal.reason()),
    };

    let place = Place {
        file: &file,
        locus: &locus,
        anchors: &anchors,
        subsystems: &subsystems,
        owners: &owners,
        documents: &documents,
        invariants: &invariants,
        works: &works,
        admission: &admission,
    };
    match scan.format {
        Format::Json => println!("{}", place.json(scan.full)),
        Format::Text => print!("{}", place.text(scan.full)),
        Format::Xml => println!("{}", place.xml(scan.full)),
    }
    Ok(0)
}

/// Документы, ссылающиеся на разметку места, и подсистемы и авторы решений среди них.
struct Cited {
    documents: Vec<Document>,
    subsystems: Vec<String>,
    owners: Vec<String>,
}

fn cited(context: &Context, anchors: &[String]) -> Cited {
    let mut found = Cited {
        documents: Vec::new(),
        subsystems: Vec::new(),
        owners: Vec::new(),
    };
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
                found.take_in(kind, id, &record);
            }
        }
    }
    found
}

impl Cited {
    /// Принимает документ вида `kind`, его подсистемы и, у решения, авторов.
    fn take_in(&mut self, kind: &str, id: String, record: &str) {
        let constraints = if kind == "decision" {
            record::field_text(record, "constraints")
                .map(|value| quoted_strings(&value))
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let subsystem_field = match kind {
            "decision" => Some("subsystems"),
            "specification" => Some("target"),
            _ => None,
        };
        if let Some(field) = subsystem_field {
            if let Some(value) = record::field_text(record, field) {
                for sub in subsystems_in(&value) {
                    if !self.subsystems.contains(&sub) {
                        self.subsystems.push(sub);
                    }
                }
            }
        }
        if kind == "decision" {
            if let Some(value) = record::field_text(record, "authors") {
                for author in quoted_strings(&value) {
                    if !self.owners.contains(&author) {
                        self.owners.push(author);
                    }
                }
            }
        }
        self.documents.push(Document {
            title: record::title(record),
            kind: kind.to_owned(),
            id,
            constraints,
        });
    }
}

/// Инварианты, которые держатся в этом месте: enforced_by называет якоря.
fn held_invariants(context: &Context, anchors: &[String]) -> Vec<Invariant> {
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
    invariants
}

/// Работы, чьи записи ссылаются на найденные документы или разметку места.
fn referencing_works(context: &Context, documents: &[Document], anchors: &[String]) -> Vec<Work> {
    let mut works = Vec::new();
    for (id, text) in records(&context.repo.root.join(context.repo.config.work_dir())) {
        if references(&text, documents, anchors) {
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
    works
}

fn refused_file(file: &str) -> Refusal {
    crate::work::refused(code::FILE_NOT_READ, format!("file {file} cannot be read"))
}

/// Идентификаторы `doc_anchor(id = "…")` файла. Комментарий разметки не
/// несёт: снятие идёт до поиска, и `doc_anchor` в тексте документа не
/// выдаётся за якорь кода (работа w-access-answers).
fn anchors_in(text: &str) -> Vec<String> {
    let text = record::strip_comments(text);
    let mut out = Vec::new();
    let mut rest = text.as_str();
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
    out
}

/// Идентификатор якоря в ссылках Rust: `plan-ir` → `anchor::plan_ir`.
fn anchor_ident(anchor: &str) -> String {
    format!("anchor::{}", anchor.replace('-', "_"))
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
}
