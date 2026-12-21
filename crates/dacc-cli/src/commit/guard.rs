//! Страж висячего снимка ревью (работа w-inflight-content-guard).
//!
//! Ревью по снимку `refs/dacc/reviewed/<w>` не приземляется: снимок вне истории
//! ветки (`review-not-durable`). Если контент той же работы уходит коммитами, пока
//! снимок висит, ревью снимка уже не сойдётся с историей. Коммит проходит всегда;
//! страж лишь называет это строкой после коммита.

use super::next::kind_of;
use super::Args;
use crate::message_rules::WORK_TRAILER;
use crate::review_binding::{differing_paths, Ignored};
use crate::{git, next_step, review_snapshot};
use std::ffi::OsString;
use std::path::Path;

/// Печатает строку стража после удачного коммита `sha`, если она есть. Только
/// текстовый ответ: заметки о коммите (`regenerated:`) в машинный исход не идут,
/// и новое поле схемы страж не вводит.
pub(super) fn announce(args: &Args, user_entry: bool, sha: &str, paths: &[OsString]) {
    if let Some(line) = warning(args, user_entry, sha, paths) {
        println!("{line}");
    }
}

/// Строка стража: вход пользователя, коммит содержания (не запись проверки), трейлер работы и
/// висящий снимок этой же работы. Деревья сравниваются с теми же прощениями, что у привязки
/// проверки ([`differing_paths`]). Всё, что не читается, молча даёт `None`.
fn warning(args: &Args, user_entry: bool, sha: &str, paths: &[OsString]) -> Option<String> {
    if !user_entry {
        return None;
    }
    let text = args.message.text()?;
    let work = next_step::trailer(&text, WORK_TRAILER)?;
    let repo = git::Repo::discover(Path::new(".")).ok()?;
    if kind_of(&repo, paths) != next_step::Kind::Content {
        return None;
    }
    let ignored = Ignored::of(&repo, &format!("{sha}^"));
    let record = |path: &OsString| {
        path.to_str()
            .is_some_and(|path| ignored.is_review(path.strip_prefix("./").unwrap_or(path)))
    };
    if paths.iter().all(record) {
        return None;
    }
    let snapshot = review_snapshot::all(&repo)
        .into_iter()
        .find(|pending| pending.work == work)?;
    let differing = differing_paths(&repo, &snapshot.sha, sha, &ignored)?;
    Some(line(work, sha, differing.is_empty()))
}

/// Текст строки: дерево коммита совпадает со снимком или расходится с ним.
fn line(work: &str, sha: &str, same_tree: bool) -> String {
    if same_tree {
        format!(
            "note: review snapshot of {work} holds the tree of this commit: the review must name {sha}, the snapshot hangs outside the history and does not land"
        )
    } else {
        format!(
            "warning: review snapshot of {work} hangs and its tree differs from this commit {sha}: a review of the snapshot will not land (review-not-durable); the review must name a commit of the history, this one or a later content commit (a new snapshot only helps to read it)"
        )
    }
}
