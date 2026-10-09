//! Коммит по решению 8.
//!
//! ```text
//! cargo dacc commit -F <message> [--log <file>] [--timeout <seconds>] [--format json|text] -- <paths…>
//! ```
//!
//! Сообщение проверяется по форме до блокировки и хуков. Пути перечисляются
//! явно — новые, изменённые и удалённые, от корня репозитория; коммитятся ровно
//! они. Параллельный коммит ждёт блокировку, а не отказывает. С `--log` вывод
//! git и хуков уходит в файл, на терминал — строки отказа и вердикт.
//!
//! Код возврата: 0 — коммит создан; 1 — git add упал; 2 — неверные аргументы
//! или окружение; 3 — блокировка не получена; 4 — коммит не создан: отказ
//! проверки сообщения, хука или самого git; 5 — по путям нечего коммитить.
//! Отказ хука называет причину в вердикте: последнюю строку `GATE FAIL:` калитки
//! или первую причину проверки сообщения вместе с её кодом; перед вердиктом —
//! `cause:`, не больше десяти строк журнала и `fix:` с командой исправления.
//! Удачный коммит работы печатает `next:` — следующую команду ритуала
//! (ADR-2026-064).
//! Последняя строка вывода — `COMMIT OK <sha>` или `COMMIT REFUSED: <reason>`;
//! с `--format json` — объект с полями `ok` и `sha`, либо `ok`, `reason` и
//! `code` при отказе.

use crate::code::{self, Code};
use crate::format::{self, Format};
use crate::lock::Lock;
use crate::render::Report;
use crate::{cause, git, layout, message, next_step};
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

/// Сколько ждать блокировку по умолчанию.
pub(crate) const DEFAULT_TIMEOUT: Duration = Duration::from_secs(600);

/// `cargo dacc commit`.
pub fn run(args: &[OsString]) -> u8 {
    run_tailed(args, &String::new)
}

/// Коммит с хвостом ответа вызывающей команды: `tail` печатается перед
/// строкой `next:` и вердиктом, чтобы вердикт остался последней строкой
/// (ADR-2026-064). Хвост вычисляется после коммита.
pub(crate) fn run_tailed(args: &[OsString], tail: &dyn Fn() -> String) -> u8 {
    let format = format::scan(args);
    let args = match Args::parse(args) {
        Ok(args) => args,
        Err(refusal) => return refusal.print(None, format),
    };
    match commit(&args) {
        Ok(sha) => {
            match format {
                Format::Text | Format::Xml => {
                    print!("{}", tail());
                    if let Some(next) = next_after(&args) {
                        println!("next: {next}");
                    }
                    println!("COMMIT OK {sha}");
                }
                Format::Json => println!("{{\"ok\":true,\"sha\":{}}}", format::string(&sha)),
            }
            0
        }
        Err(refusal) => refusal.print(args.log.as_deref(), format),
    }
}

/// Следующая команда ритуала по сообщению и путям созданного коммита.
fn next_after(args: &Args) -> Option<String> {
    let text = fs::read_to_string(&args.message).ok()?;
    let repo = git::Repo::discover(Path::new(".")).ok()?;
    let journal = repo.config.journal_file();
    let journal_commit = args
        .paths
        .iter()
        .any(|path| path.to_str() == Some(journal.as_str()));
    next_step::after_commit(&text, journal_commit)
}

struct Args {
    message: PathBuf,
    log: Option<PathBuf>,
    timeout: Duration,
    paths: Vec<OsString>,
}

impl Args {
    fn parse(args: &[OsString]) -> Result<Args, Refusal> {
        let mut message = None;
        let mut log = None;
        let mut timeout = DEFAULT_TIMEOUT;
        let mut rest = args;
        loop {
            match rest {
                [flag, value, tail @ ..] if flag.to_str() == Some("-F") => {
                    message = Some(PathBuf::from(value));
                    rest = tail;
                }
                [flag, value, tail @ ..] if flag.to_str() == Some("--log") => {
                    log = Some(absolute(Path::new(value)));
                    rest = tail;
                }
                [flag, value, tail @ ..] if flag.to_str() == Some("--timeout") => {
                    let secs = value.to_str().and_then(|v| v.parse::<u64>().ok());
                    let secs = secs.ok_or_else(|| {
                        refuse(2, code::TIMEOUT_SECONDS, "--timeout needs seconds")
                    })?;
                    timeout = Duration::from_secs(secs);
                    rest = tail;
                }
                [flag, value, tail @ ..] if flag.to_str() == Some("--format") => {
                    let value = value.to_str().ok_or_else(|| {
                        refuse(2, code::FORMAT_NOT_UTF8, "--format value is not UTF-8")
                    })?;
                    format::parse(value)
                        .map_err(|problem| refuse(2, code::FORMAT_CHOICE, problem))?;
                    rest = tail;
                }
                [separator, tail @ ..] if separator.to_str() == Some("--") => {
                    rest = tail;
                    break;
                }
                [] => break,
                [flag]
                    if matches!(
                        flag.to_str(),
                        Some("-F" | "--log" | "--timeout" | "--format")
                    ) =>
                {
                    return Err(refuse(
                        2,
                        code::FLAG_NEEDS_VALUE,
                        format!("{} needs a value", flag.to_string_lossy()),
                    ))
                }
                [other, ..] => {
                    return Err(refuse(
                        2,
                        code::UNKNOWN_ARGUMENT,
                        format!(
                            "unknown argument {}; paths are listed after --",
                            other.to_string_lossy()
                        ),
                    ))
                }
            }
        }
        let message = message
            .map(|path| absolute(&path))
            .filter(|path| File::open(path).is_ok())
            .ok_or_else(|| {
                refuse(
                    2,
                    code::MESSAGE_FILE_REQUIRED,
                    "-F <readable message file> is required",
                )
            })?;
        if rest.is_empty() {
            return Err(refuse(
                2,
                code::NO_PATHS_LISTED,
                "no paths listed: committing everything changed is refused",
            ));
        }
        Ok(Args {
            message,
            log,
            timeout,
            paths: rest.to_vec(),
        })
    }
}

/// Путь от текущего каталога: команда переходит в корень репозитория.
fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

/// Отказ: код возврата, стабильный код причины и текст для вердикта.
struct Refusal {
    exit_code: u8,
    refusal: Code,
    reason: String,
    /// Строки вывода, относящиеся к причине; пусто — берутся из журнала.
    lines: Vec<String>,
}

fn refuse(exit_code: u8, refusal: Code, reason: impl Into<String>) -> Refusal {
    Refusal {
        exit_code,
        refusal,
        reason: reason.into(),
        lines: Vec::new(),
    }
}

impl Refusal {
    /// Печатает причину, строки отказа, `fix:` и вердикт; возвращает код. В
    /// машинном формате строки отказа уходят в stderr, а на stdout — один
    /// JSON-объект.
    fn print(self, log: Option<&Path>, format: Format) -> u8 {
        let text = log.and_then(|log| fs::read(log).ok());
        let lines = if self.lines.is_empty() {
            text.map(|text| cause::evidence(&String::from_utf8_lossy(&text)))
                .unwrap_or_default()
        } else {
            self.lines.clone()
        };
        let footer = log
            .filter(|log| log.is_file())
            .map(|log| format!("full output: {}", log.display()));
        match format {
            Format::Text | Format::Xml => print!(
                "{}",
                Report::new("COMMIT REFUSED", self.refusal, &self.reason)
                    .evidence(&lines)
                    .footer(footer)
                    .text()
            ),
            Format::Json => {
                for line in lines.iter().chain(&footer) {
                    eprintln!("{line}");
                }
                println!(
                    "{{\"ok\":false,\"code\":{},\"reason\":{},\"exit_code\":{}}}",
                    format::string(self.refusal),
                    format::string(&self.reason),
                    self.exit_code
                );
            }
        }
        self.exit_code
    }
}

fn commit(args: &Args) -> Result<String, Refusal> {
    let repo = git::Repo::discover(Path::new("."))
        .map_err(|problem| refuse(2, code::REPO_DISCOVER, problem))?;
    let root = repo.root.as_path();
    let output = Output::open(args.log.as_deref())?;

    let text = fs::read_to_string(&args.message).map_err(|_| {
        refuse(
            2,
            code::MESSAGE_FILE_REQUIRED,
            "-F <readable message file> is required",
        )
    })?;
    // Форма темы — по рабочему дереву, до блокировки и до первого коммита,
    // когда в индексе правил ещё нет (решение 8). Основание проверяет хук
    // commit-msg по индексу.
    let checked = message::check_dir(root, &text, Some(&args.message))
        .map_err(|problem| refuse(2, code::MESSAGE_CONFIG, problem))?;
    if let Some(first) = checked.problems.first() {
        // Отчёт проверки остаётся в stderr (или в журнале) целиком, как прежде.
        output.note(&checked.report());
        // Вердикт несёт код и текст первой причины, а не общий отказ: у каждой
        // причины своё исправление (ADR-2026-064).
        let more = checked.problems.len() - 1;
        let reason = if more > 0 {
            format!("{} (and {more} more)", first.text)
        } else {
            first.text.clone()
        };
        return Err(refuse(4, first.code, reason));
    }

    let _lock = Lock::acquire(&repo.git_dir.join(layout::COMMIT_LOCK), args.timeout)
        .map_err(|problem| refuse(3, code::LOCK_NOT_ACQUIRED, problem))?;

    // Путь, удалённый через `git rm`, уже убран и из рабочего дерева, и из
    // индекса: git add по нему не находит ничего и отказывает. Его удаление уже
    // в индексе, поэтому в git add он не передаётся, а в коммит — передаётся.
    let to_add: Vec<&OsString> = args
        .paths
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
        .args(["diff", "--cached", "--quiet", "--"])
        .args(&args.paths)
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
        .arg(&args.message)
        .arg("--")
        .args(&args.paths);
    if !output.run(&mut commit) {
        let _ = git::command(root)
            .args(["reset", "-q", "--"])
            .args(&args.paths)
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
        return Err(refusal);
    }
    git::read(root, &["rev-parse", "--short", "HEAD"]).ok_or_else(|| {
        refuse(
            4,
            code::HEAD_NOT_READ,
            "commit created, but HEAD cannot be read",
        )
    })
}

/// Путь удалён через `git rm`: его нет ни в рабочем дереве, ни в индексе, но он
/// есть в HEAD. Путь, неизвестный git вовсе, сюда не относится — git add
/// отвергнет его как опечатку.
fn removed_from_index(root: &Path, path: &std::ffi::OsStr) -> bool {
    if root.join(path).exists() {
        return false;
    }
    let listed = |args: &[&str]| {
        git::command(root)
            .args(args)
            .arg("--")
            .arg(path)
            .stderr(Stdio::null())
            .output()
            .is_ok_and(|out| out.status.success() && !out.stdout.is_empty())
    };
    !listed(&["ls-files", "--cached"]) && listed(&["ls-tree", "-r", "--name-only", "HEAD"])
}

/// Куда идёт вывод git и хуков: в журнал или на терминал с копией в памяти.
struct Output {
    log: Option<File>,
    path: Option<PathBuf>,
    /// Копия вывода, когда журнала нет: по ней находится причина отказа хука.
    seen: Mutex<String>,
}

impl Output {
    fn open(path: Option<&Path>) -> Result<Output, Refusal> {
        let Some(path) = path else {
            return Ok(Output {
                log: None,
                path: None,
                seen: Mutex::new(String::new()),
            });
        };
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|_| {
                refuse(
                    2,
                    code::LOG_NOT_OPEN,
                    format!("cannot create a directory for {}", path.display()),
                )
            })?;
        }
        let log = File::create(path).map_err(|_| {
            refuse(
                2,
                code::LOG_NOT_OPEN,
                format!("cannot open log {}", path.display()),
            )
        })?;
        Ok(Output {
            log: Some(log),
            path: Some(path.to_path_buf()),
            seen: Mutex::new(String::new()),
        })
    }

    /// Собственное сообщение инструмента.
    fn note(&self, text: &str) {
        match self.log.as_ref() {
            Some(mut log) => {
                let _ = log.write_all(text.as_bytes());
            }
            None => eprint!("{text}"),
        }
    }

    /// Всё, что напечатали git и хуки: из журнала или из копии в памяти.
    fn text(&self) -> String {
        match &self.path {
            Some(path) => fs::read(path)
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                .unwrap_or_default(),
            None => self
                .seen
                .lock()
                .map(|seen| seen.clone())
                .unwrap_or_default(),
        }
    }

    /// Запускает команду с выводом в журнал или на терминал; успех — код 0.
    fn run(&self, command: &mut Command) -> bool {
        if let Some(log) = &self.log {
            let (Ok(out), Ok(err)) = (log.try_clone(), log.try_clone()) else {
                return false;
            };
            command.stdout(out).stderr(err);
            return command.status().is_ok_and(|status| status.success());
        }
        // Без журнала вывод идёт на терминал сразу и копируется в память.
        command.stdout(Stdio::piped()).stderr(Stdio::piped());
        let Ok(mut child) = command.spawn() else {
            return false;
        };
        let (out, err) = (child.stdout.take(), child.stderr.take());
        std::thread::scope(|scope| {
            scope.spawn(|| self.tee(out, false));
            scope.spawn(|| self.tee(err, true));
        });
        child.wait().is_ok_and(|status| status.success())
    }

    /// Строки потока — на терминал и в копию.
    fn tee(&self, stream: Option<impl Read>, to_stderr: bool) {
        let Some(stream) = stream else { return };
        let mut reader = BufReader::new(stream);
        let mut line = Vec::new();
        while reader
            .read_until(b'\n', &mut line)
            .is_ok_and(|read| read > 0)
        {
            let text = String::from_utf8_lossy(&line);
            if to_stderr {
                eprint!("{text}");
            } else {
                print!("{text}");
            }
            if let Ok(mut seen) = self.seen.lock() {
                seen.push_str(&text);
            }
            line.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    #[test]
    fn arguments_require_message_and_paths() {
        let refusal = |list: &[&str]| {
            Args::parse(&args(list))
                .err()
                .map(|r| (r.exit_code, r.reason))
        };
        let (code, reason) = refusal(&["--", "a"]).unwrap();
        assert_eq!(code, 2);
        assert!(reason.contains("-F"), "{reason}");
        let (code, reason) = refusal(&["-F", "Cargo.toml", "a"]).unwrap();
        assert_eq!(code, 2);
        assert!(reason.contains("unknown argument a"), "{reason}");
        let (_, reason) = refusal(&["-F", "Cargo.toml", "--timeout", "x", "--", "a"]).unwrap();
        assert!(reason.contains("seconds"), "{reason}");
        let (_, reason) = refusal(&["-F", "Cargo.toml", "--"]).unwrap();
        assert!(reason.contains("no paths listed"), "{reason}");
    }
}
