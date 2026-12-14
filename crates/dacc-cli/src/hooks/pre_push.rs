//! Хук pre-push, подкоманда Rust для проектов с установленным инструментом:
//! быстрый, без cargo-deny, перепроверки журнала, поиска имён и сети (решение
//! 83). Тяжёлое делает `cargo dacc push-check` до push и пишет вердикты по sha;
//! хук отказывает на ветках архива и на коммитах без вердикта текущей версии.

use crate::platform::is_null_id;
use crate::push_check::{remote, verdicts};
use crate::{code, gate, git, layout, outcome, version};
use std::fs;
use std::io::BufRead;
use std::path::Path;

/// pre-push: в удалённый репозиторий не уходят ветки архива (решение 9) и
/// коммиты, которых не видел `cargo dacc push-check` этой версии инструмента.
///
/// git передаёт на стандартный ввод строки
/// `<локальная ссылка> <локальный sha> <удалённая ссылка> <удалённый sha>`;
/// `remote` — имя настроенного удалённого репозитория или адрес (push по
/// адресу), `url` — адрес: первые два аргумента хука.
pub(super) fn pre_push(remote: Option<&str>, url: Option<&str>, input: impl BufRead) -> u8 {
    let repo = match git::Repo::discover(Path::new(".")) {
        Ok(repo) => repo,
        Err(problem) => {
            eprintln!("pre-push: {problem}");
            return 2;
        }
    };
    let words: Vec<&str> = remote.into_iter().chain(url).collect();
    let Some(remote) = remote::find(&repo, &words) else {
        let reason = "push to a configured remote by name or URL";
        eprintln!("pre-push: {reason}");
        outcome::refused(code::PUSH_REMOTE_UNKNOWN, reason);
        return 1;
    };
    let current = version::tool_version();
    let known = verdicts::read(&repo, &current);
    let mut refused = false;
    let mut missing = false;
    for line in input.lines() {
        let Ok(line) = line else {
            break;
        };
        let fields: Vec<&str> = line.split_whitespace().collect();
        let [local_ref, local_sha, remote_ref, remote_sha] = fields.as_slice() else {
            continue;
        };
        if is_null_id(local_sha) {
            continue;
        }
        if is_archive(local_ref) || is_archive(remote_ref) {
            eprintln!("pre-push: archive branch {local_ref} is not published (decision 9)");
            refused = true;
            continue;
        }
        // Аннотированный тег — отдельный объект: вердикты выданы коммиту, на
        // который он указывает, и диапазон строится от этого коммита.
        let Some(commit) = git::read(
            &repo.root,
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{local_sha}^{{commit}}"),
            ],
        ) else {
            eprintln!("pre-push: {local_ref} does not point at a commit");
            refused = true;
            continue;
        };
        let range = pushed_range(&repo, &remote, &commit, remote_sha);
        let mut args = vec!["rev-list"];
        args.extend(range.iter().map(String::as_str));
        let Some(commits) = git::read(&repo.root, &args) else {
            eprintln!("pre-push: the commits of {local_ref} cannot be listed");
            refused = true;
            continue;
        };
        let without = commits
            .lines()
            .filter(|sha| !known.commits.contains(*sha))
            .count();
        let tip_missing = !known.tips.contains(&commit);
        if without == 0 && !tip_missing {
            continue;
        }
        let target = if local_ref.starts_with("refs/") {
            local_ref
        } else {
            local_sha
        };
        eprintln!(
            "pre-push: {local_ref}: {without} commit(s) without a push-check verdict of version {current}{}{} — run: cargo dacc push-check {remote} --tip {target}",
            if tip_missing { ", tip without a tip verdict" } else { "" },
            if known.stale { " (the external-name list changed)" } else { "" }
        );
        missing = true;
    }
    if missing {
        outcome::refused(
            code::PUSH_VERDICT_MISSING,
            &format!("commits or tips without a verdict of version {current}"),
        );
        refused = true;
    }
    if refused {
        return 1;
    }
    0
}

/// Коммиты, которые уходят, аргументами `git rev-list`: всё, что есть у локальной
/// вершины и нет ни у удалённой вершины ссылки (если она известна локально), ни
/// в одной ветке этого удалённого репозитория. Это подмножество диапазона
/// `cargo dacc push-check` (`вершина --not --remotes=<remote>`): хук не
/// требует вердикта у коммита, который push-check не судил бы. Неизвестная
/// удалённая вершина — не «нечего проверять»: тогда вычитаются только ветки
/// удалённого.
pub(super) fn pushed_range(
    repo: &git::Repo,
    remote: &str,
    local: &str,
    remote_sha: &str,
) -> Vec<String> {
    let known = !is_null_id(remote_sha)
        && git::succeeds(
            &repo.root,
            &["cat-file", "-e", &format!("{remote_sha}^{{commit}}")],
        );
    let mut args = vec![local.to_owned(), "--not".to_owned()];
    if known {
        args.push(remote_sha.to_owned());
    }
    args.push(format!("--remotes={remote}"));
    args
}

fn is_archive(reference: &str) -> bool {
    reference.starts_with("refs/heads/archive/")
}

/// Выгружает дерево коммита `sha` через временный индекс, не трогая индекс
/// репозитория. Каталог и индекс выгрузки общие для процессов каталога git:
/// ссылка на замок выгрузки — доказательство, что он взят (работа
/// w-gate-export-lock); держать его надо до конца работы на дереве.
pub(crate) fn export_commit(
    repo: &git::Repo,
    sha: &str,
    tree: &Path,
    _held: &gate::ExportLock,
) -> Result<(), String> {
    let index = repo.git_dir.join(layout::PUSH_INDEX);
    let _ = fs::remove_dir_all(tree);
    fs::create_dir_all(tree).map_err(|error| error.to_string())?;
    let prefix = format!("--prefix={}/", tree.display());
    let with_index = |args: &[&str]| git::succeeds_with_index(&repo.root, &index, args);
    let exported =
        with_index(&["read-tree", sha]) && with_index(&["checkout-index", "--all", &prefix]);
    let _ = fs::remove_file(&index);
    if exported {
        Ok(())
    } else {
        Err("git read-tree or checkout-index failed".to_owned())
    }
}
