//! Кандидат приземления: дерево и висячий коммит будущего коммита работы и
//! проверка его сообщения. Ссылки не двигаются, хуки не запускаются.

use crate::work::{refused, usage, Refusal};
use crate::{cause, code, git, layout, message};
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::Stdio;

/// Дерево будущего коммита: HEAD с путями из рабочего дерева, во временном
/// индексе. `Err` — git отказал; в нём строки stderr git, не больше
/// [`cause::EVIDENCE_LINES`].
pub(super) fn candidate_tree(repo: &git::Repo, paths: &[OsString]) -> Result<String, Vec<String>> {
    let index = repo.git_dir.join(layout::DONE_INDEX);
    let _ = fs::remove_file(&index);
    let run = |args: &[&str], paths: &[OsString]| {
        let output = git::command(&repo.root)
            .env("GIT_INDEX_FILE", &index)
            .args(args)
            .args(paths)
            .stdout(Stdio::null())
            .output();
        match output {
            Ok(out) if out.status.success() => Ok(()),
            Ok(out) => Err(cause_lines(&out.stderr)),
            Err(error) => Err(vec![format!("git did not start: {error}")]),
        }
    };
    // Без путей `git add -A --` добавил бы всё дерево: пустой набор — это HEAD.
    let built = run(&["read-tree", "HEAD"], &[]).and_then(|()| {
        if paths.is_empty() {
            Ok(())
        } else {
            run(&["add", "-A", "--"], paths)
        }
    });
    let tree = built.and_then(|()| {
        let out = git::command(&repo.root)
            .env("GIT_INDEX_FILE", &index)
            .arg("write-tree")
            .output()
            .map_err(|error| vec![format!("git did not start: {error}")])?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
        } else {
            Err(cause_lines(&out.stderr))
        }
    });
    let _ = fs::remove_file(&index);
    tree
}

/// Строки stderr git: непустые, не больше [`cause::EVIDENCE_LINES`].
fn cause_lines(stderr: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(stderr)
        .lines()
        .map(str::trim_end)
        .filter(|line| !line.trim().is_empty())
        .take(cause::EVIDENCE_LINES)
        .map(str::to_owned)
        .collect()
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
    let tree = candidate_tree(repo, paths).map_err(|lines| {
        refused(
            code::GIT_ADD_FAILED,
            "git add failed on the listed paths: the tree of the future commit is not built",
        )
        .with_lines(lines)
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

/// Дерево и висячий коммит будущего коммита работы; сообщение проверено тем
/// же правилом, что и хук commit-msg по индексу. Пути не названы, а содержания
/// в коммитах работы нет — отказ: приземлять нечего.
pub(super) fn candidate_for(
    repo: &git::Repo,
    id: &str,
    paths: &[OsString],
    text: &str,
    nothing_named: bool,
) -> Result<(String, String), Refusal> {
    let message_file = repo.git_dir.join(layout::DONE_MESSAGE);
    fs::write(&message_file, text).map_err(|error| {
        usage(
            code::COMMIT_MESSAGE_NOT_WRITTEN,
            format!("commit message not written: {error}"),
        )
    })?;
    let candidate = candidate_commit(repo, paths, &message_file);
    let _ = fs::remove_file(&message_file);
    let (tree_id, commit) = candidate?;
    check_message(&repo.root, &commit)?;
    if nothing_named && !crate::work_range::has_content(repo, &commit, id) {
        // Причина начинается с команды и работы: по ним совет отличает `work done` от `commit`.
        return Err(usage(
            code::NO_PATHS_LISTED,
            format!(
                "work done {id}: no paths listed and no modified tracked files to commit by default, and no commit of the work carries content (the journal and the plan records do not): there is nothing to land"
            ),
        ));
    }
    Ok((tree_id, commit))
}
