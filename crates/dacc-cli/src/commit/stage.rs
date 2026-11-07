//! Индексация путей и сам git commit: одна попытка коммита по набору путей.

use super::output::Output;
use super::paths::removed_from_index;
use super::{refuse, Refusal};
use crate::{cause, code, git};
use std::ffi::OsString;
use std::path::Path;
use std::process::Stdio;

/// Одна попытка: `git add` путей и `git commit --only` по ним. Отказ хука
/// возвращает индекс к HEAD по этим путям и несёт причину из вывода.
/// `commit_tier` просит хук об ярусе коммита вместо яруса записей.
pub(super) fn attempt(
    root: &Path,
    output: &Output,
    paths: &[OsString],
    message: &Path,
    commit_tier: bool,
) -> Result<(), Refusal> {
    // Путь, удалённый через `git rm`, уже убран и из рабочего дерева, и из
    // индекса: git add по нему не находит ничего и отказывает. Его удаление уже
    // в индексе, поэтому в git add он не передаётся, а в коммит — передаётся.
    let to_add: Vec<&OsString> = paths
        .iter()
        .filter(|path| !removed_from_index(root, path))
        .collect();
    if !to_add.is_empty() {
        let mut add = git::command(root);
        add.args(["add", "-A", "--"]).args(&to_add);
        if !output.run(&mut add) {
            let mut refusal = refuse(
                1,
                code::GIT_ADD_FAILED,
                "git add failed on the listed paths",
            );
            refusal.lines = cause::evidence(&output.text());
            return Err(refusal);
        }
    }
    let staged = git::command(root)
        .args(["diff", "--cached", "--quiet", "--no-textconv", "--"])
        .args(paths)
        .status();
    if staged.is_ok_and(|status| status.code() == Some(0)) {
        return Err(refuse(
            code::EXIT_NOTHING_TO_COMMIT,
            code::NOTHING_TO_COMMIT,
            "nothing to commit in the listed paths",
        ));
    }

    let mut commit = git::command(root);
    commit
        .args(["commit", "--only", "--cleanup=strip", "-F"])
        .arg(message)
        .arg("--")
        .args(paths);
    if commit_tier {
        commit.env(crate::hooks::tier::COMMIT_TIER_ENV, "1");
    }
    if output.run(&mut commit) {
        return Ok(());
    }
    let _ = git::command(root)
        .args(["reset", "-q", "--"])
        .args(paths)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    // Причина — в выводе хука: последняя строка калитки или первая причина
    // проверки сообщения; без неё остаётся общий отказ.
    let text = output.text();
    let mut refusal = match cause::from_output(&text) {
        Some(found) => refuse(4, found.code, found.reason),
        None => refuse(
            4,
            code::COMMIT_FAILED,
            "git commit created no commit: a hook refused or git itself failed (see the output)",
        ),
    };
    refusal.lines = cause::evidence(&text);
    Err(refusal)
}
