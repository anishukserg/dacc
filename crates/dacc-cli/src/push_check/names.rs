//! Внешние имена в истории отправляемых коммитов (решение 9, работа
//! w-names-guard): тот же поиск, что у шага калитки, в Rust и без `git grep`.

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

/// Кэш вердиктов: id блоба, область поиска и для `Scope::Identifiers` отпечаток
/// набора идентификаторов (у прочих областей — 0).
type VerdictCache = HashMap<(String, Scope, u64), bool>;

/// Пути файлов коммита, где стоит имя; `None` — коммит не прочитан.
/// `verdicts` — кэш на весь диапазон: у коммитов общие блобы, а перечни разные.
fn files_with_names(
    repo: &git::Repo,
    reader: &mut BlobReader,
    verdicts: &mut VerdictCache,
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
        None => gate::Boundary::default(),
    };
    let listing_key = boundary.identifiers_key();
    let mut found = Vec::new();
    for (path, id) in blobs {
        let scope = gate::scope_of(&boundary, &path);
        let set = if scope == Scope::Identifiers {
            listing_key
        } else {
            0
        };
        let key = (id, scope, set);
        let hit = if let Some(&hit) = verdicts.get(&key) {
            hit
        } else {
            let hit = gate::has_external_name(&reader.read(&key.0)?, lowered, scope, &boundary);
            verdicts.insert(key, hit);
            hit
        };
        if hit {
            found.push(path);
        }
    }
    Some(found)
}

/// Граница истории отправляемой вершины: директива `@history-boundary`
/// перечня `local:doc/names-boundary.txt`. `Ok(None)` — перечня или директивы
/// нет, история судится вся. Граница, которая записана неверно, не коммит этого
/// репозитория или не предок вершины, — `Err`: отказ, а не пропуск.
fn history_boundary(repo: &git::Repo, local: &str) -> Result<Option<String>, String> {
    let file = format!("{local}:{}", layout::NAMES_BOUNDARY);
    if !git::succeeds(&repo.root, &["cat-file", "-e", &file]) {
        return Ok(None);
    }
    let text = git::read(&repo.root, &["show", &file])
        .ok_or_else(|| format!("{} of {local} cannot be read", layout::NAMES_BOUNDARY))?;
    let parsed = gate::parse_boundary(&text);
    let Some(id) = parsed.history_boundary()? else {
        return Ok(None);
    };
    if !git::succeeds(&repo.root, &["cat-file", "-e", &format!("{id}^{{commit}}")]) {
        return Err(format!(
            "history boundary {id} is not a commit of this repository"
        ));
    }
    if !git::succeeds(&repo.root, &["merge-base", "--is-ancestor", id, local]) {
        return Err(format!(
            "history boundary {id} is not in the history of {local}"
        ));
    }
    Ok(Some(id.to_owned()))
}

/// История отправляемых коммитов без внешних имён в файлах и сообщениях.
/// Судятся коммиты, которых у удалённого репозитория ещё нет
/// (`pushed_range`). Файлы судит `gate::has_external_name` — тот же код, что у
/// шага калитки, независимый от локали и от атрибутов: `git grep -I` объявлял
/// двоичным всё, что помечено `-diff`, а `git grep -i` сворачивал регистр
/// не-ASCII по локали процесса (работа w-names-guard). Сбой чтения — отказ.
///
/// Перечень отправляемой вершины может задать границу истории (работа
/// w-names-history-boundary): предки границы, как и всё, что уже на удалённом,
/// не судятся; судятся коммиты после неё.
pub(crate) fn history_problems(
    repo: &git::Repo,
    range: Vec<String>,
    local: &str,
    names: &[String],
    notes: &mut Vec<String>,
) -> Vec<String> {
    let boundary = match history_boundary(repo, local) {
        Ok(boundary) => boundary,
        Err(problem) => return vec![format!("{problem} — external names not checked")],
    };
    let mut args = vec!["rev-list".to_owned()];
    args.extend(range);
    if let Some(id) = &boundary {
        // Диапазон новой ссылки уже содержит `--not`: после него граница
        // идёт как есть, второй `--not` вернул бы её в положительные.
        if !args.iter().any(|arg| arg == "--not") {
            args.push("--not".to_owned());
        }
        args.push(id.clone());
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let Some(commits) = git::read(&repo.root, &args) else {
        return vec![format!(
            "history of {local} cannot be read — external names not checked"
        )];
    };
    if let Some(id) = &boundary {
        notes.push(format!(
            "external names: {} commit(s) after the history boundary {}",
            commits.lines().count(),
            id.get(..12).unwrap_or(id)
        ));
    }
    let Some(mut reader) = BlobReader::start(repo) else {
        return vec!["git cat-file did not start — external names not checked".to_owned()];
    };
    let lowered = gate::lowercase_names(names);
    let mut verdicts = HashMap::new();
    let mut found = Vec::new();
    for commit in commits.lines() {
        let Some(files) = files_with_names(repo, &mut reader, &mut verdicts, commit, &lowered)
        else {
            found.push(format!("external name search in {commit} failed"));
            continue;
        };
        let message = git::read(&repo.root, &["log", "-1", "--format=%B", commit])
            .unwrap_or_default()
            .to_lowercase();
        let in_message = lowered.iter().any(|name| message.contains(name.as_str()));
        if files.is_empty() && !in_message {
            continue;
        }
        let short = git::read(&repo.root, &["rev-parse", "--short", commit])
            .unwrap_or_else(|| commit.to_owned());
        found.push(format!("commit {short} contains an external name"));
        found.extend(files.into_iter().map(|file| format!("  file: {file}")));
        if in_message {
            found.push("  in the commit message".to_owned());
        }
    }
    found
}
