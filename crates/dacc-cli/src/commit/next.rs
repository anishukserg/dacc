//! Следующая команда ритуала после коммита (ADR-2026-064).

use super::Args;
use crate::{git, next_step};
use std::ffi::OsString;
use std::path::Path;

/// Следующая команда ритуала по сообщению и путям созданного коммита.
pub(super) fn next_after(args: &Args, paths: &[OsString]) -> Option<String> {
    let text = args.message.text()?;
    let repo = git::Repo::discover(Path::new(".")).ok()?;
    next_step::after_commit(&text, kind_of(&repo, paths))
}

/// Что записал коммит с путями `paths`: журнал, планирование или содержание.
pub(super) fn kind_of(repo: &git::Repo, paths: &[OsString]) -> next_step::Kind {
    let journal = repo.config.journal_file();
    if paths
        .iter()
        .any(|path| path.to_str() == Some(journal.as_str()))
    {
        next_step::Kind::Journal
    } else if is_planning(&repo.config.work_dir(), paths) {
        next_step::Kind::Planning
    } else {
        next_step::Kind::Content
    }
}

/// Коммит планирует: все его пути — записи работ реестра.
fn is_planning(work_dir: &str, paths: &[OsString]) -> bool {
    let prefix = format!("{}/", work_dir.trim_end_matches('/'));
    !paths.is_empty()
        && paths.iter().all(|path| {
            path.to_str()
                .is_some_and(|path| path.strip_prefix("./").unwrap_or(path).starts_with(&prefix))
        })
}
