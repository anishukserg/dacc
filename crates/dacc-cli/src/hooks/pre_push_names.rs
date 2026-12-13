//! Внешние имена в истории отправляемых коммитов (решение 9, работа
//! w-names-guard): тот же поиск, что у шага калитки, в Rust и без `git grep`.

use super::pre_push::pushed_range;
use crate::{gate, git, layout};
use gate::Scope;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Stdio};

/// Один процесс `git cat-file --batch`: запрос — ответ, по одному блобу.
///
/// Строка запроса пишется, и ответ читается целиком до следующего запроса:
/// вход не копится в pipe, пока git ждёт, когда его выход прочтут, — тот тупик
/// ловила работа w-gate-hash-pipe (буфер pipe у пользователя 8 КБ). Ошибка
/// чтения — `None`, а не пропуск блоба.
struct BlobReader {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
}

impl BlobReader {
    fn start(repo: &git::Repo) -> Option<BlobReader> {
        let mut child = git::command(&repo.root)
            .args(["cat-file", "--batch"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        };
        Some(BlobReader {
            child,
            stdin: Some(stdin),
            stdout: BufReader::new(stdout),
        })
    }

    /// Содержимое блоба `id`; `None` — git не ответил, блоба нет или это не блоб.
    fn read(&mut self, id: &str) -> Option<Vec<u8>> {
        let stdin = self.stdin.as_mut()?;
        stdin.write_all(format!("{id}\n").as_bytes()).ok()?;
        stdin.flush().ok()?;
        let mut header = String::new();
        self.stdout.read_line(&mut header).ok()?;
        // `<id> <тип> <размер>`; у отсутствующего объекта — `<id> missing`.
        let mut fields = header.split_whitespace().skip(1);
        let kind = fields.next()?;
        let size: usize = fields.next()?.parse().ok()?;
        let mut content = vec![0; size];
        self.stdout.read_exact(&mut content).ok()?;
        // Содержимое завершает перевод строки.
        let mut end = [0];
        self.stdout.read_exact(&mut end).ok()?;
        (kind == "blob").then_some(content)
    }
}

impl Drop for BlobReader {
    fn drop(&mut self) {
        // Закрытый вход — конец работы git; без `wait` остался бы зомби.
        self.stdin.take();
        let _ = self.child.wait();
    }
}

/// Блобы дерева коммита: путь и id, `git ls-tree -r -z`. Вложенные репозитории
/// (записи `commit`) не блобы и пропускаются. `None` — git не прочёл дерево.
fn blobs(repo: &git::Repo, commit: &str) -> Option<Vec<(String, String)>> {
    let out = git::command(&repo.root)
        .args(["ls-tree", "-r", "-z", commit])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let mut blobs = Vec::new();
    for record in out
        .stdout
        .split(|&byte| byte == 0)
        .filter(|r| !r.is_empty())
    {
        // `<режим> <тип> <id>\t<путь>`
        let record = String::from_utf8_lossy(record);
        let (meta, path) = record.split_once('\t')?;
        let mut fields = meta.split(' ');
        let (_mode, kind, id) = (fields.next()?, fields.next()?, fields.next()?);
        if kind == "blob" {
            blobs.push((path.to_owned(), id.to_owned()));
        }
    }
    Some(blobs)
}

/// Пути файлов коммита, где стоит имя; `None` — коммит не прочитан.
/// `verdicts` — кэш по id блоба и области поиска на весь диапазон: у коммитов
/// общие блобы.
fn files_with_names(
    repo: &git::Repo,
    reader: &mut BlobReader,
    verdicts: &mut HashMap<(String, Scope), bool>,
    commit: &str,
    lowered: &[String],
) -> Option<Vec<String>> {
    let blobs = blobs(repo, commit)?;
    // Перечень границы — из того же коммита; нет файла — нет исключений.
    let boundary = match blobs
        .iter()
        .find(|(path, _)| path == layout::NAMES_BOUNDARY)
    {
        Some((_, id)) => gate::parse_boundary(&String::from_utf8_lossy(&reader.read(id)?)),
        None => Default::default(),
    };
    let mut found = Vec::new();
    for (path, id) in blobs {
        let scope = gate::scope_of(&boundary, &path);
        if scope == Scope::Nothing {
            continue;
        }
        let hit = match verdicts.get(&(id.clone(), scope)) {
            Some(&hit) => hit,
            None => {
                let hit = gate::has_external_name(&reader.read(&id)?, lowered, scope);
                verdicts.insert((id, scope), hit);
                hit
            }
        };
        if hit {
            found.push(path);
        }
    }
    Some(found)
}

/// История отправляемых коммитов без внешних имён в файлах и сообщениях.
/// Судятся коммиты, которых у удалённого репозитория ещё нет
/// (`pushed_range`). Файлы судит `gate::has_external_name` — тот же код, что у
/// шага калитки, независимый от локали и от атрибутов: `git grep -I` объявлял
/// двоичным всё, что помечено `-diff`, а `git grep -i` сворачивал регистр
/// не-ASCII по локали процесса (работа w-names-guard). Сбой чтения — отказ.
pub(super) fn history_is_clean(
    repo: &git::Repo,
    remote: Option<&str>,
    local: &str,
    remote_sha: &str,
    names: &[String],
) -> bool {
    let mut args = vec!["rev-list".to_owned()];
    args.extend(pushed_range(repo, remote, local, remote_sha));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let Some(commits) = git::read(&repo.root, &args) else {
        eprintln!("pre-push: history of {local} cannot be read — external names not checked");
        return false;
    };
    let Some(mut reader) = BlobReader::start(repo) else {
        eprintln!("pre-push: git cat-file did not start — external names not checked");
        return false;
    };
    let lowered = gate::lowercase_names(names);
    let mut verdicts = HashMap::new();
    let mut clean = true;
    for commit in commits.lines() {
        let Some(files) = files_with_names(repo, &mut reader, &mut verdicts, commit, &lowered)
        else {
            eprintln!("pre-push: external name search in {commit} failed");
            clean = false;
            continue;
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
