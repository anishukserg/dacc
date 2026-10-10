//! Сверка приземлений `self` (ADR-2026-063, `work done`): событие landed с
//! `commit = "self"` лежит в том же коммите, что и содержание работы, поэтому
//! хэша коммита в нём нет. Гарантия прежняя — дерево без журнала у коммита
//! приземления равно дереву события, — но коммит находится иначе:
//!
//! - событие, уже внесённое историей опоры, сверяется с коммитом, который
//!   первым добавил его строки в журнал: хэш дерева без журнала этого коммита
//!   обязан равняться `tree` события;
//! - событие, которого в истории опоры ещё нет, вносит проверяемое дерево, и его
//!   `tree` равно хэшу дерева без журнала самого проверяемого дерева
//!   (`--content-hash`). Хэш неизвестен — сверить нечем, и это отказ: гарантия
//!   не молчит там, где не может проверить.

use super::Gate;
use crate::{git, proof};
use dacc_journal::{Event, Kind};
use std::collections::HashMap;

/// Ключ `self`-приземления: работа и дерево события.
type Key = (String, String);

impl Gate {
    /// Проблемы приземлений `self` среди событий проверяемого дерева.
    pub(super) fn self_landed_problems(&self, events: &[Event]) -> Vec<String> {
        let landed: Vec<&Event> = events
            .iter()
            .filter(|event| event.kind.is_self_landed())
            .collect();
        if landed.is_empty() {
            return Vec::new();
        }
        let introduced = self.introduced_self_landings();
        let journal = self.config.journal_dir();
        let mut problems = Vec::new();
        for event in landed {
            let Kind::Landed { tree, .. } = &event.kind else {
                continue;
            };
            let key = (event.subject.id().to_owned(), tree.clone());
            match introduced.get(&key) {
                Some(commit) => {
                    if proof::content_hash(&self.root, &journal, commit).as_deref()
                        != Some(tree.as_str())
                    {
                        problems.push(format!(
                            "{}: the tree of commit {commit} without the journal differs from the event tree (commit = self)",
                            event.file
                        ));
                    }
                }
                None => match self.content_hash.as_deref() {
                    Some(hash) if hash == tree => {}
                    Some(_) => problems.push(format!(
                        "{}: the event tree differs from the tree without the journal of the commit being made (commit = self)",
                        event.file
                    )),
                    None => problems.push(format!(
                        "{}: commit = self is in no commit of the history and the tree hash of the checked tree is unknown (pass --content-hash)",
                        event.file
                    )),
                },
            }
        }
        problems
    }

    /// Приземления `self` истории опоры: работа и дерево события — коммит,
    /// первым добавивший их в журнал. Журнал только дописывается, поэтому строки
    /// события появляются в одном коммите: `commit = "self"` и следом `tree`.
    fn introduced_self_landings(&self) -> HashMap<Key, String> {
        let file = self.config.journal_file();
        let dir = self.config.journal_dir();
        let Some(log) = git::read(
            &self.root,
            &[
                "log",
                "--no-color",
                "--no-ext-diff",
                "-p",
                "-U0",
                "--format=%x00%H",
                &self.base,
                "--",
                &file,
                &dir,
            ],
        ) else {
            return HashMap::new();
        };
        let mut introduced = HashMap::new();
        // Журнал выводится от новых коммитов к старым: поздняя запись перекрывается
        // ранней, и остаётся коммит, добавивший событие первым.
        for section in log.split('\0').filter(|section| !section.is_empty()) {
            let mut lines = section.lines();
            let Some(commit) = lines.next().map(str::trim) else {
                continue;
            };
            let (mut work, mut pending) = (String::new(), false);
            for line in lines {
                let Some(added) = line.strip_prefix('+') else {
                    continue;
                };
                if let Some(value) = field(added, "work") {
                    work = value.to_owned();
                    pending = false;
                } else if added == "commit = \"self\"" {
                    pending = true;
                } else if let Some(tree) = field(added, "tree").filter(|_| pending) {
                    introduced.insert((work.clone(), tree.to_owned()), commit.to_owned());
                    pending = false;
                }
            }
        }
        introduced
    }
}

/// Значение строки `key = "value"`.
fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.strip_prefix(key)?
        .strip_prefix(" = \"")?
        .strip_suffix('"')
}

#[cfg(test)]
mod tests {
    use super::field;

    #[test]
    fn field_reads_a_flat_pair() {
        assert_eq!(field("tree = \"abc\"", "tree"), Some("abc"));
        assert_eq!(field("tree = \"abc\"", "work"), None);
        assert_eq!(field("treeish = \"abc\"", "tree"), None);
    }
}
