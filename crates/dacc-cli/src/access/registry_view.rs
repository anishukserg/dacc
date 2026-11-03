//! Ответы `show`, `refs` и `find` с потолком в байтах (RFC-0004, решение 73,
//! работа w-access-budgets): ответ собирается уже усечённым [`super::form::fit`] —
//! длина считается по готовому ответу, а не по частям, поэтому экранирование
//! JSON и подвал усечения учтены. Усечение идёт по границе элемента — строки
//! записи, связи, совпадения, — а не байта: ни строка, ни многобайтовый символ
//! не разрезаются. Усечение названо: в тексте строкой `shown X of Y …` с тем,
//! как получить остальное, в JSON — полями `shown`, `total` и `truncated`, как
//! у `ls`. `--full` потолок снимает.

use super::facts::{self, Edge, Field};
use super::form::{clip, fit, json_string, limit};

/// Запись реестра для ответа `show`: шапка, поля вида и текст построчно.
pub(super) struct Show<'a> {
    pub(super) kind: &'a str,
    pub(super) id: &'a str,
    pub(super) status: &'a str,
    pub(super) title: &'a str,
    pub(super) fields: Option<&'a [(String, Field)]>,
    pub(super) text: &'a str,
    /// Откуда запись, если не из реестра дерева: поставляемая с инструментом названа здесь
    /// строкой `source:` в тексте и полем `source` в JSON. У записи реестра — `None`.
    pub(super) source: Option<&'a str>,
}

/// Наибольшая длина заголовка в шапке: шапка не режется по элементам, и без
/// запаса заголовок необычной длины один выбил бы ответ за потолок.
const TITLE_MAX: usize = 300;

impl Show<'_> {
    fn title(&self, full: bool) -> String {
        if full {
            self.title.to_owned()
        } else {
            clip(self.title, TITLE_MAX)
        }
    }

    /// Строки текста записи с их концами: склейка всех равна тексту.
    fn lines(&self) -> Vec<&str> {
        self.text.split_inclusive('\n').collect()
    }

    /// Ответ текстом: шапка, поля, первые строки записи и, при усечении, подвал
    /// с числом отброшенных строк и командой для остального.
    pub(super) fn text(&self, full: bool) -> String {
        let lines = self.lines();
        let title = self.title(full);
        fit(lines.len(), limit(full), |cut| {
            let mut out = format!("{} {} [{}] {title}\n", self.kind, self.id, self.status);
            if let Some(source) = self.source {
                out.push_str(&format!("source: {source}\n"));
            }
            if let Some(fields) = self.fields {
                out.push_str(&facts::lines(fields));
                out.push('\n');
            }
            out.push_str(&lines[..cut.shown].concat());
            if cut.truncated() {
                if !out.ends_with('\n') {
                    out.push('\n');
                }
                out.push_str(&format!(
                    "shown {} of {} lines ({} dropped); the whole record: cargo dacc show {} --full\n",
                    cut.shown,
                    cut.total,
                    cut.dropped(),
                    self.id
                ));
            }
            out
        })
    }

    /// Ответ машинным форматом: поле `text` — первые строки записи, а
    /// `shown`, `total` и `truncated` называют их число.
    pub(super) fn json(&self, full: bool) -> String {
        let lines = self.lines();
        let title = self.title(full);
        let mut fields = self.fields.map_or_else(String::new, |fields| {
            format!(", \"fields\": {}", facts::pairs_json(fields))
        });
        if let Some(source) = self.source {
            fields.push_str(&format!(", \"source\": {}", json_string(source)));
        }
        fit(lines.len(), limit(full), |cut| {
            format!(
                "{{\"schema\": \"dacc-show\", \"kind\": {}, \"id\": {}, \"status\": {}, \"title\": {}, \"text\": {}{fields}, {}}}",
                json_string(self.kind),
                json_string(self.id),
                json_string(self.status),
                json_string(&title),
                json_string(&lines[..cut.shown].concat()),
                cut.json()
            )
        })
    }
}

/// Раздел `refs`: связь исходящая, входящая или место в коде.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Outgoing,
    Incoming,
    Code,
}

/// Связи записи: исходящие, входящие и места в коде.
pub(super) struct Refs<'a> {
    pub(super) id: &'a str,
    pub(super) outgoing: &'a [Edge],
    pub(super) incoming: &'a [Edge],
    pub(super) places: &'a [(String, usize)],
}

impl Refs<'_> {
    /// Все связи по порядку ответа: исходящие, входящие, места в коде.
    fn items(&self) -> Vec<(Section, String, String)> {
        let edge = |section, edge: &Edge| {
            (
                section,
                edge.to_string(),
                facts::edges_json(std::slice::from_ref(edge)),
            )
        };
        let mut items: Vec<(Section, String, String)> = Vec::new();
        items.extend(self.outgoing.iter().map(|e| edge(Section::Outgoing, e)));
        items.extend(self.incoming.iter().map(|e| edge(Section::Incoming, e)));
        items.extend(self.places.iter().map(|(file, line)| {
            (
                Section::Code,
                format!("code {file}:{line}"),
                format!("{{\"file\": {}, \"line\": {line}}}", json_string(file)),
            )
        }));
        items
    }

    pub(super) fn text(&self, full: bool) -> String {
        let items = self.items();
        fit(items.len(), limit(full), |cut| {
            let mut out = format!("record {}\n", self.id);
            if items.is_empty() {
                out.push_str("no references\n");
            }
            for (section, text, _) in &items[..cut.shown] {
                let arrow = if *section == Section::Outgoing {
                    "->"
                } else {
                    "<-"
                };
                out.push_str(&format!("  {arrow} {text}\n"));
            }
            if cut.truncated() {
                out.push_str(&format!(
                    "shown {} of {} links; the rest: cargo dacc refs {} --full\n",
                    cut.shown, cut.total, self.id
                ));
            }
            out
        })
    }

    /// Машинный ответ; последний байт — перевод строки, как у прежнего ответа
    /// (печатающая команда добавляет к нему свой).
    pub(super) fn json(&self, full: bool) -> String {
        let items = self.items();
        fit(items.len(), limit(full).saturating_sub(1), |cut| {
            let part = |section| {
                items[..cut.shown]
                    .iter()
                    .filter(|(kind, _, _)| *kind == section)
                    .map(|(_, _, json)| json.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            format!(
                "{{\"schema\": \"dacc-refs\", \"id\": {}, \"outgoing\": [{}], \"incoming\": [{}], \"code\": [{}], {}}}\n",
                json_string(self.id),
                part(Section::Outgoing),
                part(Section::Incoming),
                part(Section::Code),
                cut.json()
            )
        })
    }
}

/// Совпадения поиска: вид, slug и заголовок.
pub(super) struct Found<'a> {
    pub(super) query: &'a str,
    pub(super) matches: &'a [(String, String, String)],
}

impl Found<'_> {
    pub(super) fn text(&self, full: bool) -> String {
        if self.matches.is_empty() {
            return format!("no matches for {:?}\n", self.query);
        }
        fit(self.matches.len(), limit(full), |cut| {
            let mut out = String::new();
            for (kind, id, title) in &self.matches[..cut.shown] {
                out.push_str(&format!("{kind} {id} — {title}\n"));
            }
            if cut.truncated() {
                out.push_str(&format!(
                    "shown {} of {} matches; a narrower query returns fewer: cargo dacc find <more specific text>\n",
                    cut.shown, cut.total
                ));
            }
            out
        })
    }

    /// Машинный ответ; последний байт — перевод строки (см. [`Refs::json`]).
    pub(super) fn json(&self, full: bool) -> String {
        fit(self.matches.len(), limit(full).saturating_sub(1), |cut| {
            let items: Vec<String> = self.matches[..cut.shown]
                .iter()
                .map(|(kind, id, title)| {
                    format!(
                        "{{\"kind\": {}, \"id\": {}, \"title\": {}}}",
                        json_string(kind),
                        json_string(id),
                        json_string(title)
                    )
                })
                .collect();
            format!(
                "{{\"schema\": \"dacc-find\", \"matches\": [{}], {}}}\n",
                items.join(", "),
                cut.json()
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::form::ACCESS_LIMIT;

    /// Машинные ответы refs и find печатаются с лишним переводом строки: они
    /// укладываются в потолок вместе с ним при любом остатке длины идентификатора.
    #[test]
    fn the_printed_answers_are_within_the_ceiling_at_every_residue() {
        for pad in 1..40 {
            let id = "r".repeat(pad);
            let outgoing: Vec<Edge> = (0..3000)
                .map(|i| Edge::named("work", &format!("w-{i:05}")))
                .collect();
            let links = Refs {
                id: &id,
                outgoing: &outgoing,
                incoming: &[],
                places: &[],
            };
            assert!(links.json(false).len() < ACCESS_LIMIT, "refs {pad}");
            assert!(links.text(false).len() <= ACCESS_LIMIT, "refs text {pad}");
            let matches: Vec<(String, String, String)> = (0..3000)
                .map(|i| ("work".to_owned(), format!("w-{i:05}"), id.clone()))
                .collect();
            let found = Found {
                query: "q",
                matches: &matches,
            };
            assert!(found.json(false).len() < ACCESS_LIMIT, "find {pad}");
            assert!(found.text(false).len() <= ACCESS_LIMIT, "find text {pad}");
        }
    }
}
