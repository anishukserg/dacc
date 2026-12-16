//! Порождённые файлы и грязный журнал для `cargo dacc status`. Файла нет — у проверки нет
//! предмета, как у шага калитки. Дерево, чьё закрепление старше инструмента, порождённых
//! файлов не судит: их ведёт версия закрепления (ADR-2026-076, работа w-tool-tree-compat).

use super::{item, Item};
use crate::work::Context;
use crate::{changelog_emit, journal_tx, rules_emit, version, workspace};
use std::fs;

/// Устаревшее: элементы и команды исправления по приоритету; закрепление, если оно старше
/// инструмента и порождённые файлы не судились.
pub(super) struct Stale {
    pub(super) items: Vec<Item>,
    pub(super) generated: Option<String>,
    pub(super) journal: Option<String>,
    pub(super) pinned: Option<version::Pinned>,
}

fn stale_item(what: &str, problem: &str, fix: &str) -> Item {
    item(
        &format!("{what} {problem}: {fix}"),
        &[("what", what), ("problem", problem), ("fix", fix)],
    )
}

/// Порождённые файлы и грязный журнал. Файла нет — у проверки нет предмета,
/// как у шага калитки.
pub(super) fn stale(context: &Context) -> Stale {
    let repo = &context.repo;
    let mut out = Stale {
        items: Vec::new(),
        generated: None,
        journal: None,
        pinned: version::older_tree(&repo.root),
    };
    let judged = out.pinned.is_none();
    let mut generated = |what: &str, problem: &str, fix: &str| {
        out.items.push(stale_item(what, problem, fix));
        out.generated.get_or_insert_with(|| fix.to_owned());
    };
    let agents = repo.root.join("AGENTS.md");
    if judged
        && agents.is_file()
        && fs::read_to_string(&agents).unwrap_or_default()
            != crate::access::directives(&repo.config)
    {
        generated("AGENTS.md", "is stale", "cargo dacc emit all");
    }
    let snapshot = workspace::path(&repo.root, &repo.config);
    let shown = format!("{}/{}", repo.config.doc, workspace::FILE);
    if judged && snapshot.is_file() {
        match workspace::render(&repo.root) {
            Err(problem) => generated(
                &shown,
                &format!("cannot be checked ({problem})"),
                "cargo dacc emit workspace",
            ),
            Ok(fresh) if fs::read_to_string(&snapshot).unwrap_or_default() != fresh => {
                generated(&shown, "is stale", "cargo dacc emit workspace");
            }
            Ok(_) => {}
        }
    }
    let has_records = fs::read_dir(repo.root.join(&repo.config.doc).join("rule"))
        .is_ok_and(|mut entries| entries.next().is_some());
    if judged && (repo.root.join(rules_emit::RULES_FILE).is_file() || has_records) {
        match rules_emit::render(&repo.root, &repo.config) {
            Err((_, problem)) => generated(
                "rule projections",
                &format!("cannot be checked ({problem})"),
                "cargo dacc emit rules",
            ),
            Ok(fresh) => {
                let paths = rules_emit::stale(&repo.root, &fresh);
                if !paths.is_empty() {
                    let names = match paths.len() {
                        1..=2 => paths.join(", "),
                        n => format!("{}, {} and {} more", paths[0], paths[1], n - 2),
                    };
                    generated(&names, "are stale", "cargo dacc emit rules");
                }
            }
        }
    }
    let notes = if judged {
        changelog_emit::fresh(&repo.root, &repo.config)
    } else {
        Ok(None)
    };
    match notes {
        Ok(Some(notes)) if notes.stale() => {
            generated(
                changelog_emit::FILE,
                "is stale",
                "cargo dacc emit changelog",
            );
        }
        Err((_, problem)) => generated(
            changelog_emit::FILE,
            &format!("cannot be checked ({problem})"),
            "cargo dacc emit changelog",
        ),
        _ => {}
    }
    if journal_tx::dirty_problem(repo).is_some() {
        let file = repo.config.journal_file();
        let fix = format!("git checkout -- {file}");
        out.items
            .push(stale_item(&file, "has uncommitted changes", &fix));
        out.journal = Some(fix);
    }
    out
}
