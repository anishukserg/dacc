//! Ответ `where` в трёх формах — текст, JSON, XML — с потолком в байтах
//! (RFC-0004, решение 73, работа w-access-budgets). Единица усечения —
//! запись ответа: якорь, документ, инвариант или работа места; шапка места
//! (файл, член, компонент, владелец, правила) не режется. Ответ собирается
//! уже усечённым [`fit`] по готовой длине, поэтому экранирование и подвал
//! учтены; `--full` потолок снимает.

use super::admission::{self, Admission};
use super::form::{fit, json_string, limit, xml_string, Cut};
use super::locate::Locus;
use super::Work;

/// Документ, ссылающийся на якорь места.
pub(super) struct Document {
    pub(super) id: String,
    pub(super) kind: String,
    pub(super) title: String,
    /// Запреты решения (`constraints`), если документ — решение.
    pub(super) constraints: Vec<String>,
}

/// Инвариант, который держится в этом месте (`enforced_by`).
pub(super) struct Invariant {
    pub(super) id: String,
    pub(super) statement: String,
}

const GATES: &[&str] = &["fmt", "clippy", "test", "doc", "msrv", "deny", "attacks"];

/// Всё, что известно о месте: части одного ответа.
pub(super) struct Place<'a> {
    pub(super) file: &'a str,
    pub(super) locus: &'a Locus,
    pub(super) anchors: &'a [String],
    pub(super) subsystems: &'a [String],
    pub(super) owners: &'a [String],
    pub(super) documents: &'a [Document],
    pub(super) invariants: &'a [Invariant],
    pub(super) works: &'a [Work],
    pub(super) admission: &'a Admission,
}

/// Сколько записей каждого раздела вошло в усечённый ответ.
struct Parts {
    anchors: usize,
    documents: usize,
    invariants: usize,
    works: usize,
}

impl Place<'_> {
    /// Записей в ответе: якоря, документы, инварианты и работы — единица
    /// `shown` и `total`.
    fn total(&self) -> usize {
        self.anchors.len() + self.documents.len() + self.invariants.len() + self.works.len()
    }

    /// Первые `shown` записей по порядку ответа, разложенные по разделам.
    fn parts(&self, shown: usize) -> Parts {
        let mut left = shown;
        let mut take = |len: usize| {
            let taken = left.min(len);
            left -= taken;
            taken
        };
        Parts {
            anchors: take(self.anchors.len()),
            documents: take(self.documents.len()),
            invariants: take(self.invariants.len()),
            works: take(self.works.len()),
        }
    }

    pub(super) fn text(&self, full: bool) -> String {
        fit(self.total(), limit(full), |cut| self.text_of(cut))
    }

    fn text_of(&self, cut: Cut) -> String {
        let file = self.file;
        let parts = self.parts(cut.shown);
        let mut out = format!(
            "file {file}\nmember: {}\ncomponent: {}\n",
            self.locus.member, self.locus.component
        );
        if !self.subsystems.is_empty() {
            out.push_str(&format!("subsystems: {}\n", self.subsystems.join(", ")));
        }
        out.push_str(&format!(
            "owner: {}\nrules: {}\n",
            self.locus.owner, self.locus.rules
        ));
        if self.anchors.is_empty() {
            out.push_str(&format!("no doc_anchor markup in {file}\n"));
            return out;
        }
        if parts.anchors > 0 {
            out.push_str(&format!(
                "anchors: {}\n",
                self.anchors[..parts.anchors].join(", ")
            ));
        }
        if !self.owners.is_empty() {
            out.push_str(&format!("owners: {}\n", self.owners.join(", ")));
        }
        out.push_str(&format!("gates: {}\n", GATES.join(", ")));
        if parts.documents > 0 {
            out.push_str("documents:\n");
            for document in &self.documents[..parts.documents] {
                out.push_str(&format!(
                    "  {} {} — {}\n",
                    document.kind, document.id, document.title
                ));
                for constraint in &document.constraints {
                    out.push_str(&format!("    - {constraint}\n"));
                }
            }
        }
        if parts.invariants > 0 {
            out.push_str("invariants:\n");
            for invariant in &self.invariants[..parts.invariants] {
                out.push_str(&format!("  {} — {}\n", invariant.id, invariant.statement));
            }
        }
        if parts.works > 0 {
            out.push_str("works:\n");
            for work in &self.works[..parts.works] {
                out.push_str(&format!(
                    "  {} [{}] — {}\n",
                    work.id, work.state, work.title
                ));
            }
        }
        out.push_str(&admission::text_line(self.admission));
        if cut.truncated() {
            out.push_str(&format!(
                "shown {} of {} entries; the rest: cargo dacc where --file {file} --full\n",
                cut.shown, cut.total
            ));
        }
        out
    }

    /// Машинный ответ; последний байт — перевод строки, как у прежнего ответа
    /// (печатающая команда добавляет к нему свой).
    pub(super) fn json(&self, full: bool) -> String {
        fit(self.total(), limit(full).saturating_sub(1), |cut| {
            self.json_of(cut)
        })
    }

    fn json_of(&self, cut: Cut) -> String {
        let parts = self.parts(cut.shown);
        let strings = |items: &[String]| {
            items
                .iter()
                .map(|item| json_string(item))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let documents: Vec<String> = self.documents[..parts.documents]
            .iter()
            .map(|document| {
                format!(
                    "{{\"kind\": {}, \"id\": {}, \"title\": {}, \"constraints\": [{}]}}",
                    json_string(&document.kind),
                    json_string(&document.id),
                    json_string(&document.title),
                    strings(&document.constraints)
                )
            })
            .collect();
        let invariants: Vec<String> = self.invariants[..parts.invariants]
            .iter()
            .map(|invariant| {
                format!(
                    "{{\"id\": {}, \"statement\": {}}}",
                    json_string(&invariant.id),
                    json_string(&invariant.statement)
                )
            })
            .collect();
        let works: Vec<String> = self.works[..parts.works]
            .iter()
            .map(|work| {
                format!(
                    "{{\"id\": {}, \"state\": {}, \"title\": {}}}",
                    json_string(&work.id),
                    json_string(&work.state),
                    json_string(&work.title)
                )
            })
            .collect();
        let gates: Vec<String> = GATES.iter().map(|gate| (*gate).to_owned()).collect();
        format!(
            "{{\"schema\": \"dacc-where\", \"file\": {}, \"member\": {}, \"component\": {}, \"owner\": {}, \"rules\": {}, \"anchors\": [{}], \"subsystems\": [{}], \"owners\": [{}], \"gates\": [{}], \"documents\": [{}], \"invariants\": [{}], \"works\": [{}]{}, {}}}\n",
            json_string(self.file),
            json_string(&self.locus.member),
            json_string(&self.locus.component),
            json_string(&self.locus.owner),
            json_string(&self.locus.rules),
            strings(&self.anchors[..parts.anchors]),
            strings(self.subsystems),
            strings(self.owners),
            strings(&gates),
            documents.join(", "),
            invariants.join(", "),
            works.join(", "),
            admission::json_fragment(self.admission),
            cut.json()
        )
    }

    /// Ответ версионированным контрактом XML; усечённый ответ называет себя
    /// элементом `truncated`.
    pub(super) fn xml(&self, full: bool) -> String {
        fit(self.total(), limit(full).saturating_sub(1), |cut| {
            self.xml_of(cut)
        })
    }

    fn xml_of(&self, cut: Cut) -> String {
        let parts = self.parts(cut.shown);
        let mut out = format!(
            "<where schema=\"dacc-where\" version=\"1\" file=\"{}\">\n",
            xml_string(self.file)
        );
        out.push_str(&format!(
            "  <member name=\"{}\"/>\n  <component id=\"{}\" owner=\"{}\" rules=\"{}\"/>\n",
            xml_string(&self.locus.member),
            xml_string(&self.locus.component),
            xml_string(&self.locus.owner),
            xml_string(&self.locus.rules)
        ));
        for sub in self.subsystems {
            out.push_str(&format!("  <subsystem name=\"{}\"/>\n", xml_string(sub)));
        }
        if self.anchors.is_empty() {
            out.push_str("  <no_markup/>\n</where>\n");
            return out;
        }
        for anchor in &self.anchors[..parts.anchors] {
            out.push_str(&format!("  <anchor id=\"{}\"/>\n", xml_string(anchor)));
        }
        for owner in self.owners {
            out.push_str(&format!("  <owner name=\"{}\"/>\n", xml_string(owner)));
        }
        for gate in GATES {
            out.push_str(&format!("  <gate name=\"{}\"/>\n", xml_string(gate)));
        }
        for document in &self.documents[..parts.documents] {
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
        for invariant in &self.invariants[..parts.invariants] {
            out.push_str(&format!(
                "  <invariant id=\"{}\" statement=\"{}\"/>\n",
                xml_string(&invariant.id),
                xml_string(&invariant.statement)
            ));
        }
        for work in &self.works[..parts.works] {
            out.push_str(&format!(
                "  <work id=\"{}\" state=\"{}\" title=\"{}\"/>\n",
                xml_string(&work.id),
                xml_string(&work.state),
                xml_string(&work.title)
            ));
        }
        out.push_str(&admission::xml_fragment(self.admission));
        if cut.truncated() {
            out.push_str(&format!(
                "  <truncated shown=\"{}\" total=\"{}\"/>\n",
                cut.shown, cut.total
            ));
        }
        out.push_str("</where>\n");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::form::ACCESS_LIMIT;

    fn locus() -> Locus {
        Locus {
            member: "m".to_owned(),
            component: "c".to_owned(),
            subsystem: None,
            owner: "o".to_owned(),
            rules: "r".to_owned(),
        }
    }

    /// Ответ, который печатает команда, не больше потолка при любом остатке
    /// длины шапки по модулю размера записи: JSON и XML печатаются с лишним
    /// переводом строки, и без его учёта ответ вылез бы за потолок ровно на байт
    /// на каждом n-м размере шапки.
    #[test]
    fn the_printed_answer_is_within_the_ceiling_at_every_residue() {
        let anchors: Vec<String> = (0..3000).map(|i| format!("a{i:05}")).collect();
        let admission = admission::denied("x");
        let locus = locus();
        for pad in 1..40 {
            let file = "f".repeat(pad);
            let place = Place {
                file: &file,
                locus: &locus,
                anchors: &anchors,
                subsystems: &[],
                owners: &[],
                documents: &[],
                invariants: &[],
                works: &[],
                admission: &admission,
            };
            assert!(place.text(false).len() <= ACCESS_LIMIT, "text {pad}");
            assert!(place.json(false).len() < ACCESS_LIMIT, "json {pad}");
            assert!(place.xml(false).len() < ACCESS_LIMIT, "xml {pad}");
            assert!(place.json(true).len() > ACCESS_LIMIT, "full {pad}");
        }
    }
}
