//! Хук pre-push: ветки архива, политика зависимостей, внешние имена в
//! истории (решения 9 и 13) и приземления в журнале отправляемых коммитов
//! (работа w-gate-landing-recheck).

use crate::platform::is_null_id;
use crate::{gate, git, layout};
use std::fs;
use std::io::BufRead;
use std::path::Path;
use std::process::Stdio;

/// Строк cargo-deny, которые pre-push показывает при отказе.
const DENY_LINES: usize = 20;

/// pre-push: в удалённый репозиторий не уходят ветки архива (решение 9),
/// вершина, зависимости которой не проходят политику по свежей базе
/// (решение 13), история с именами внешних проектов (решение 9) и журнал, где
/// отправляемые коммиты приземляют работы мимо проверок `work land` (хук
/// pre-commit обходится `git commit --no-verify`, а отсюда коммит уходит в
/// общий репозиторий).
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
    let list = repo.common_dir.join("info").join(layout::EXTERNAL_NAMES);
    let names = gate::read_external_names(&list);
    if names.is_empty() {
        eprintln!(
            "pre-push: external name list {} is empty or not set — history was not checked for external names",
            list.display()
        );
    }
    let mut refused = false;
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
        if !dependencies_pass(&repo, local_sha) {
            refused = true;
        }
        if !names.is_empty() && !history_is_clean(&repo, local_sha, remote_sha, &names) {
            refused = true;
        }
        if !landings_pass(&repo, remote, local_sha, remote_sha) {
            refused = true;
        }
    }
    if refused {
        eprintln!("PUSH REFUSED");
        return 1;
    }
    0
}

/// Приземления в журнале коммитов, которые уходят: каждый коммит, тронувший
/// журнал, судится калиткой от своего родителя (`gate::recheck_range`).
/// Диапазон — от удалённой вершины до локальной; новая ссылка и вершина,
/// которой нет локально, — все коммиты, которых нет ни в одной удалённой ветке
/// этого репозитория (без таких — вся история): неизвестный диапазон не должен
/// означать «нечего проверять».
fn landings_pass(repo: &git::Repo, remote: Option<&str>, local: &str, remote_sha: &str) -> bool {
    let known = !is_null_id(remote_sha)
        && git::succeeds(
            &repo.root,
            &["cat-file", "-e", &format!("{remote_sha}^{{commit}}")],
        );
    let range = if known {
        vec![format!("{remote_sha}..{local}")]
    } else {
        let remotes = remote.map_or_else(
            || "--remotes".to_owned(),
            |name| format!("--remotes={name}"),
        );
        vec![local.to_owned(), "--not".to_owned(), remotes]
    };
    let problems = gate::recheck_range(repo, range, local);
    for problem in &problems {
        eprintln!("pre-push: journal landing recheck: {problem}");
    }
    problems.is_empty()
}

fn is_archive(reference: &str) -> bool {
    reference.starts_with("refs/heads/archive/")
}

/// Политика deny.toml со свежей базой уязвимостей на выгруженном дереве
/// вершины (решение 13): проверяется то, что публикуется, а не рабочее дерево.
fn dependencies_pass(repo: &git::Repo, sha: &str) -> bool {
    let short =
        git::read(&repo.root, &["rev-parse", "--short", sha]).unwrap_or_else(|| sha.to_owned());
    let in_commit =
        |path: &str| git::succeeds(&repo.root, &["cat-file", "-e", &format!("{sha}:{path}")]);
    if !in_commit(layout::MANIFEST) {
        eprintln!("pre-push: no Cargo.toml in {short} — dependencies were not checked");
        return true;
    }
    if !in_commit(layout::DENY_POLICY) {
        eprintln!("pre-push: no deny.toml in {short} — no dependency policy is set (decision 13)");
        return false;
    }
    if !gate::installed("cargo-deny") {
        eprintln!("pre-push: cargo-deny is not installed — cargo install cargo-deny --locked");
        return false;
    }
    // Замок выгрузки держится до конца проверки: cargo-deny читает выгруженное
    // дерево (работа w-gate-export-lock).
    let export = match gate::ExportLock::acquire(repo) {
        Ok(export) => export,
        Err(problem) => {
            eprintln!("pre-push: tree {short} not exported: {problem}");
            return false;
        }
    };
    let tree = repo.git_dir.join(layout::PUSH_TREE);
    if let Err(problem) = export_commit(repo, sha, &tree, &export) {
        eprintln!("pre-push: tree {short} not exported: {problem}");
        return false;
    }
    let log = repo.git_dir.join(layout::PUSH_DENY_LOG);
    let mut deny = gate::cargo_command(&tree, &repo.root.join(layout::GATE_TARGET));
    deny.args([
        "deny",
        "--manifest-path",
        layout::MANIFEST,
        "--config",
        layout::DENY_POLICY,
        "--locked",
        "check",
    ]);
    let passed = fs::File::create(&log)
        .and_then(|out| Ok((out.try_clone()?, out)))
        .and_then(|(err, out)| deny.stdin(Stdio::null()).stdout(out).stderr(err).status())
        .is_ok_and(|status| status.success());
    if passed {
        return true;
    }
    let text = gate::read_lossy(&log);
    for line in text
        .lines()
        .filter(|line| line.starts_with("error") || line.starts_with("bug"))
        .take(DENY_LINES)
    {
        eprintln!("{line}");
    }
    if let Some(summary) = text.lines().last() {
        eprintln!("{summary}");
    }
    eprintln!(
        "pre-push: dependencies of {short} did not pass cargo-deny, full output: {}",
        log.display()
    );
    false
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
    let with_index = |args: &[&str]| {
        git::command(&repo.root)
            .env("GIT_INDEX_FILE", &index)
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    };
    let exported =
        with_index(&["read-tree", sha]) && with_index(&["checkout-index", "--all", &prefix]);
    let _ = fs::remove_file(&index);
    if exported {
        Ok(())
    } else {
        Err("git read-tree or checkout-index failed".to_owned())
    }
}

/// История от удалённой вершины до локальной без внешних имён в файлах и
/// сообщениях. Если удалённой вершины нет локально, проверяется вся история
/// локальной: неизвестный диапазон не должен означать «нечего проверять».
fn history_is_clean(repo: &git::Repo, local: &str, remote: &str, names: &[String]) -> bool {
    let range = format!("{remote}..{local}");
    let listed = if is_null_id(remote) {
        None
    } else {
        git::read(&repo.root, &["rev-list", &range])
    };
    let Some(commits) = listed.or_else(|| git::read(&repo.root, &["rev-list", local])) else {
        eprintln!("pre-push: history of {local} cannot be read — external names not checked");
        return false;
    };
    let lowered: Vec<String> = names.iter().map(|name| name.to_lowercase()).collect();
    let mut clean = true;
    for commit in commits.lines() {
        let mut grep = git::command(&repo.root);
        grep.args(["grep", "-I", "-i", "-l", "-F"]);
        for name in names {
            grep.arg("-e").arg(name);
        }
        grep.args([commit, "--", "."]).stderr(Stdio::null());
        let prefix = format!("{commit}:");
        let files: Vec<String> = match grep.output() {
            Ok(out) if out.status.code() == Some(0) => String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(|line| line.strip_prefix(&prefix).unwrap_or(line).to_owned())
                .collect(),
            Ok(out) if out.status.code() == Some(1) => Vec::new(),
            _ => {
                eprintln!("pre-push: external name search in {commit} failed");
                clean = false;
                continue;
            }
        };
        let message = git::read(&repo.root, &["log", "-1", "--format=%B", commit])
            .unwrap_or_default()
            .to_lowercase();
        let in_message = lowered.iter().any(|name| message.contains(name.as_str()));
        if files.is_empty() && !in_message {
            continue;
        }
        clean = false;
        let short = git::read(&repo.root, &["rev-parse", "--short", commit])
            .unwrap_or_else(|| commit.to_owned());
        eprintln!("pre-push: commit {short} contains an external name");
        for file in files {
            eprintln!("  file: {file}");
        }
        if in_message {
            eprintln!("  in the commit message");
        }
    }
    clean
}
