//! Хук pre-push, подкоманда Rust для проектов с установленным инструментом:
//! быстрый, без cargo-deny, перепроверки журнала, поиска имён и сети (решение
//! 83). Тяжёлое делает `cargo dacc push-check` до push и пишет вердикты по sha;
//! хук отказывает на ветках архива и на коммитах без вердикта текущей версии.

use crate::platform::is_null_id;
use crate::push_check::verdicts;
use crate::{gate, git, layout, outcome, version};
use std::fs;
use std::io::BufRead;
use std::path::Path;

/// pre-push: в удалённый репозиторий не уходят ветки архива (решение 9) и
/// коммиты, которых не видел `cargo dacc push-check` этой версии инструмента.
///
/// git передаёт на стандартный ввод строки
/// `<локальная ссылка> <локальный sha> <удалённая ссылка> <удалённый sha>`;
/// `remote` — имя удалённого репозитория, первый аргумент хука.
pub(super) fn pre_push(remote: Option<&str>, input: impl BufRead) -> u8 {
    let repo = match git::Repo::discover(Path::new(".")) {
        Ok(repo) => repo,
        Err(problem) => {
            eprintln!("pre-push: {problem}");
            return 2;
        }
    };
    let current = version::tool_version();
    let known = verdicts::read(&repo.common_dir, &current);
    let mut refused = false;
    let mut missing = 0;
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
        let range = pushed_range(&repo, remote, local_sha, remote_sha);
        let mut args = vec!["rev-list"];
        args.extend(range.iter().map(String::as_str));
        let Some(commits) = git::read(&repo.root, &args) else {
            eprintln!("pre-push: the commits of {local_ref} cannot be listed");
            refused = true;
            continue;
        };
        missing += commits.lines().filter(|sha| !known.contains(*sha)).count();
    }
    if missing > 0 {
        eprintln!(
            "pre-push: {missing} commit(s) without a push-check verdict of version {current} — run: cargo dacc push-check"
        );
        outcome::refused(
            crate::code::PUSH_VERDICT_MISSING,
            &format!("{missing} commit(s) without a verdict of version {current}"),
        );
        refused = true;
    }
    if refused {
        return 1;
    }
    0
}

/// Коммиты, которые уходят, аргументами `git rev-list`. Диапазон — от удалённой
/// вершины до локальной; новая ссылка и вершина, которой нет локально, — все
/// коммиты, которых нет ни в одной удалённой ветке этого репозитория (без таких
/// — вся история): неизвестный диапазон не должен означать «нечего проверять», а
/// история, уже лежащая на удалённом, не судится заново.
pub(super) fn pushed_range(
    repo: &git::Repo,
    remote: Option<&str>,
    local: &str,
    remote_sha: &str,
) -> Vec<String> {
    let known = !is_null_id(remote_sha)
        && git::succeeds(
            &repo.root,
            &["cat-file", "-e", &format!("{remote_sha}^{{commit}}")],
        );
    if known {
        return vec![format!("{remote_sha}..{local}")];
    }
    let remotes = remote.map_or_else(
        || "--remotes".to_owned(),
        |name| format!("--remotes={name}"),
    );
    vec![local.to_owned(), "--not".to_owned(), remotes]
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
