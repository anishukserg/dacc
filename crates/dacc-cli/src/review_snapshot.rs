//! Снимок для проверки (работа w-review-snapshot-ref): `cargo dacc review
//! snapshot <w-slug>` фиксирует рабочее дерево коммитом поверх HEAD и держит
//! его ссылкой `refs/dacc/reviewed/<работа>` в общем каталоге git.
//!
//! Зачем. Автор отдаёт проверяющему дерево, которое ещё не закоммичено.
//! Висячий коммит `git stash create` не держит ничто, и сборка мусора может
//! удалить его, пока проверяющий читает; ссылка делает коммит достижимым.
//!
//! Чем снимок не является. Это удобство для ЧТЕНИЯ, а не для приземления
//! (ADR-2026-079, работа w-review-binding-durable): снимок не предок ветки, и
//! проверка, называющая его, приземлиться не может — `review-not-durable`
//! ([`crate::review_durable`]). Приземляемая проверка называет коммит истории:
//! содержание закоммичено, проверка называет этот коммит (дерево то же).
//!
//! Как. Дерево собирается во временном индексе каталога git рабочей копии
//! (`GIT_INDEX_FILE`): `read-tree HEAD`, затем `add -A` — правки и удаления
//! отслеживаемого и неотслеживаемые файлы с учётом `.gitignore`. Рабочий
//! индекс и рабочее дерево не затрагиваются, хуки не запускаются, stash не
//! трогается. Родитель снимка — HEAD; повторный вызов заменяет ссылку. Дерево
//! снимка не может нести ссылку на вложенный репозиторий, которой нет в HEAD:
//! это отказ, как у `commit` и `work done`.
//!
//! Жизнь ссылки. Приземление (`work land`, `work done`) и `work drop` снимают
//! ссылку работы после успеха ([`crate::claims::finished`]); `status`
//! перечисляет работы с ожидающим снимком. Ссылка завершённой работы
//! ожидающей не считается.

use crate::format::{self, Format};
use crate::git::{self, Repo};
use crate::work::{refused, stage_text, usage, usage_of, work_number, Context, Refusal};
use crate::{code, layout};
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::Stdio;

/// Начало имени ссылок снимков.
const PREFIX: &str = "refs/dacc/reviewed/";

/// Режим записи вложенного репозитория (gitlink) в дереве git.
const GITLINK: &str = "160000";

fn ref_name(work: &str) -> String {
    format!("{PREFIX}{work}")
}

/// Снимок, прочитанный из общего хранилища ссылок.
pub(crate) struct Pending {
    pub work: String,
    pub sha: String,
}

/// Все снимки репозитория по порядку имён ссылок.
pub(crate) fn all(repo: &Repo) -> Vec<Pending> {
    let listing = git::read(
        &repo.root,
        &["for-each-ref", "--format=%(refname) %(objectname)", PREFIX],
    )
    .unwrap_or_default();
    listing
        .lines()
        .filter_map(|line| {
            let (name, sha) = line.split_once(' ')?;
            Some(Pending {
                work: name.strip_prefix(PREFIX)?.to_owned(),
                sha: sha.to_owned(),
            })
        })
        .collect()
}

/// Снимает ссылку снимка работы; нет ссылки — нечего снимать.
pub(crate) fn release(repo: &Repo, work: &str) {
    let _ = git::succeeds(&repo.root, &["update-ref", "-d", &ref_name(work)]);
}

/// `cargo dacc review snapshot <w-slug> [--format json]`.
pub fn run(args: &[OsString]) -> u8 {
    let format = format::scan(args);
    let outcome = crate::work::words(args).and_then(|(words, trailers)| {
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        match (words.as_slice(), trailers.is_empty()) {
            (["snapshot", id], true) => snapshot(id, format),
            _ => Err(usage(code::USAGE, usage_of("review"))),
        }
    });
    crate::access::finish_json(format, outcome)
}

fn snapshot(id: &str, format: Format) -> Result<u8, Refusal> {
    if format == Format::Xml {
        return Err(usage(
            code::FORMAT_CHOICE,
            "xml is supported by map and where",
        ));
    }
    let number = work_number(id)?;
    // `open`, а не `open_reading`: команда не читает состояние git, которое
    // git обновляет сам, и рабочий индекс остаётся нетронутым.
    let context = Context::open()?;
    context.own_work(id)?;
    let stage = context.journal.stage(&number);
    if stage.is_finished() {
        return Err(refused(
            code::WORK_STAGE,
            format!("work {id} is already {}", stage_text(stage)),
        ));
    }
    let repo = &context.repo;
    let parent =
        git_out(repo, None, &["rev-parse", "--verify", "HEAD^{commit}"]).map_err(|problem| {
            not_written(&format!(
                "HEAD names no commit, the parent of a snapshot: {problem}"
            ))
        })?;
    let tree = working_tree(repo, &parent)?;
    let message = format!("review snapshot of {id}\n");
    let sha = git_out(
        repo,
        None,
        &["commit-tree", &tree, "-p", &parent, "-m", &message],
    )
    .map_err(|problem| not_written(&problem))?;
    let name = ref_name(id);
    let reflog = format!("review snapshot of {id}");
    git_out(repo, None, &["update-ref", "-m", &reflog, &name, &sha])
        .map_err(|problem| not_written(&problem))?;

    let next = format!(
        "the reviewer reads it (git show {sha}); the snapshot is dangling and cannot be landed: commit the content and have the review! name that commit (the tree is the same) in reviewed: Reviewed::Commit(CommitSha::new(\"<sha of that commit>\")); then cargo dacc work done {id} -m \"<subject>\""
    );
    crate::outcome::data(
        "snapshot",
        format!(
            "{{\"work\":{},\"ref\":{},\"sha\":{},\"parent\":{}}}",
            format::string(id),
            format::string(&name),
            format::string(&sha),
            format::string(&parent)
        ),
    );
    crate::outcome::next(&next);
    // С `--format json` вывод — только исход, его печатает `main`.
    if format != Format::Json {
        println!("ref: {name} -> {sha} (parent {parent})");
        println!("next: {next}");
        println!("SNAPSHOT OK {sha}");
    }
    Ok(0)
}

fn not_written(problem: &str) -> Refusal {
    usage(
        code::SNAPSHOT_NOT_WRITTEN,
        format!("the snapshot is not written: {problem}"),
    )
}

/// Вывод git без завершающих пробелов; отказ несёт первую строку сообщения git.
/// С `index` git работает над этим индексом, а не над рабочим.
fn git_out(repo: &Repo, index: Option<&Path>, args: &[&str]) -> Result<String, String> {
    let mut command = git::command(&repo.root);
    if let Some(index) = index {
        command.env("GIT_INDEX_FILE", index);
    }
    let out = command
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("git {} did not start: {error}", args[0]))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_owned());
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let cause = stderr.lines().next().unwrap_or("no message");
    Err(format!("git {} failed: {cause}", args[0]))
}

/// Дерево рабочего дерева во временном индексе, который убирается всегда.
fn working_tree(repo: &Repo, parent: &str) -> Result<String, Refusal> {
    let name = format!("{}-{}", layout::REVIEW_INDEX, std::process::id());
    let index = repo.git_dir.join(name);
    let _ = fs::remove_file(&index);
    let built = build_tree(repo, &index, parent);
    let _ = fs::remove_file(&index);
    built
}

/// Пути вложенных репозиториев (gitlink) в индексе.
fn gitlinks(repo: &Repo, index: &Path) -> Result<BTreeSet<String>, Refusal> {
    let listing = git_out(repo, Some(index), &["ls-files", "--stage", "-z"])
        .map_err(|problem| not_written(&problem))?;
    Ok(listing
        .split('\0')
        .filter(|entry| entry.starts_with(GITLINK))
        .filter_map(|entry| entry.split_once('\t'))
        .map(|(_, path)| path.to_owned())
        .collect())
}

fn build_tree(repo: &Repo, index: &Path, parent: &str) -> Result<String, Refusal> {
    let indexed = |args: &[&str]| git_out(repo, Some(index), args).map_err(|p| not_written(&p));
    indexed(&["read-tree", parent])?;
    let known = gitlinks(repo, index)?;
    indexed(&["add", "-A"])?;
    if let Some(nested) = gitlinks(repo, index)?.difference(&known).next() {
        return Err(usage(
            code::NESTED_REPOSITORY,
            format!("{nested} is (or lies in) a nested git repository: git would record it as a gitlink"),
        ));
    }
    indexed(&["write-tree"])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ссылка снимка лежит под общим префиксом, и имя работы читается из неё.
    #[test]
    fn the_ref_name_is_the_prefix_and_the_work() {
        assert_eq!(ref_name("w-review"), "refs/dacc/reviewed/w-review");
        assert_eq!(ref_name("w-review").strip_prefix(PREFIX), Some("w-review"));
    }
}
