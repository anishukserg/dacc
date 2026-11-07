//! Кандидат приземления: дерево и висячий коммит будущего коммита работы и
//! проверка его сообщения. Ссылки не двигаются, хуки не запускаются.

use crate::code;
use crate::work::{refused, usage, Refusal};
use crate::{git, layout, message};
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::Stdio;

/// Дерево будущего коммита: HEAD с путями из рабочего дерева, во временном
/// индексе. `None` — git отказал.
pub(super) fn candidate_tree(repo: &git::Repo, paths: &[OsString]) -> Option<String> {
    let index = repo.git_dir.join(layout::DONE_INDEX);
    let _ = fs::remove_file(&index);
    let run = |args: &[&str], paths: &[OsString]| {
        git::command(&repo.root)
            .env("GIT_INDEX_FILE", &index)
            .args(args)
            .args(paths)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    };
    // Без путей `git add -A --` добавил бы всё дерево: пустой набор — это HEAD.
    let built =
        run(&["read-tree", "HEAD"], &[]) && (paths.is_empty() || run(&["add", "-A", "--"], paths));
    let tree = built
        .then(|| {
            git::command(&repo.root)
                .env("GIT_INDEX_FILE", &index)
                .arg("write-tree")
                .stderr(Stdio::null())
                .output()
                .ok()
                .filter(|out| out.status.success())
                .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
        })
        .flatten();
    let _ = fs::remove_file(&index);
    tree
}

/// Висячий коммит дерева будущего коммита поверх HEAD с сообщением из файла.
/// То же дерево, что и у HEAD, — отказ: коммитить нечего; кроме пустого набора
/// путей (`work done` без путей): коммит приземления несёт один журнал.
pub(super) fn candidate_commit(
    repo: &git::Repo,
    paths: &[OsString],
    message: &Path,
) -> Result<(String, String), Refusal> {
    let root = repo.root.as_path();
    let tree = candidate_tree(repo, paths).ok_or_else(|| {
        refused(
            code::GIT_ADD_FAILED,
            "git add failed on the listed paths: the tree of the future commit is not built",
        )
    })?;
    if !paths.is_empty()
        && git::read(root, &["rev-parse", "HEAD^{tree}"]).as_deref() == Some(tree.as_str())
    {
        return Err(refused(
            code::NOTHING_TO_COMMIT,
            "nothing to commit in the listed paths",
        ));
    }
    let commit = git::command(root)
        .args(["commit-tree", &tree, "-p", "HEAD", "-F"])
        .arg(message)
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
        .ok_or_else(|| {
            usage(
                code::TREE_NOT_READ,
                "git commit-tree did not create the commit object of the future tree",
            )
        })?;
    Ok((tree, commit))
}

/// Проверка сообщения по дереву будущего коммита: форма темы, основание,
/// допрос и ослабление храповика — всё, что хук commit-msg проверит по индексу.
pub(super) fn check_message(root: &Path, commit: &str) -> Result<(), Refusal> {
    let checked = message::check_commit(root, commit)
        .map_err(|problem| usage(code::MESSAGE_CONFIG, problem))?;
    let Some(first) = checked.problems.first() else {
        return Ok(());
    };
    let more = checked.problems.len() - 1;
    let reason = if more > 0 {
        format!("{} (and {more} more)", first.text)
    } else {
        first.text.clone()
    };
    Err(refused(first.code, reason))
}
