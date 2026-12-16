//! Коммит по решению 8.
//!
//! ```text
//! cargo dacc commit (-F <message> | -m <text>…) [--log <file>] [--timeout <seconds>] [--no-regen] [--commit-tier] [--format json|text] [-- <paths…>]
//! ```
//!
//! Сообщение — файл `-F` или повторяемый `-m`, как в git: части склеиваются пустыми строками; `-m`
//! вместе с `-F` — отказ по использованию. Оно проверяется по форме до блокировки и хуков. Пути от
//! корня репозитория — новые, изменённые и удалённые; коммитятся ровно они. Без `--` и путей берутся
//! изменённые и удалённые отслеживаемые файлы (`git diff --name-only HEAD` вместе с индексом);
//! неотслеживаемый файл коммитится, только если назван. Путь во вложенном репозитории (каталог с
//! `.git`-файлом или каталогом) — отказ `nested-repository`: git записал бы его как gitlink. Так же
//! отказывает каталог в списке (`.`, `crates`), под которым лежит вложенный репозиторий не из
//! `.gitignore`: отказ называет этот репозиторий. Сам корень дерева (`.`, начало `./`) вложенным не
//! считается. Проверка одна для явных путей и для набора по умолчанию. Параллельный коммит ждёт
//! блокировку, а не отказывает: сначала журнальную (`DACC_JOURNAL_LOCK_WAIT`, иначе `--timeout`),
//! затем блокировку коммита. С `--log` вывод git и хуков уходит в файл, на терминал — отказ и вердикт.
//!
//! Ярус калитки выбирает хук pre-commit по путям коммита (ADR-2026-077): коммит
//! одних записей реестра идёт ярусом записей, остальные — ярусом коммита.
//! `--commit-tier` просит ярус коммита и для записей: он передаётся хуку
//! переменной окружения `DACC_COMMIT_TIER`.
//!
//! Код возврата: 0 — коммит создан; 1 — git add упал; 2 — неверные аргументы
//! или окружение; 3 — блокировка не получена; 4 — коммит не создан: отказ
//! проверки сообщения, хука или самого git; 5 — по путям нечего коммитить.
//! Отказ хука называет причину в вердикте: последнюю строку `GATE FAIL:` калитки
//! или первую причину проверки сообщения вместе с её кодом; перед вердиктом —
//! `cause:`, не больше десяти строк журнала и `fix:` с командой исправления.
//! Удачный коммит работы печатает `next:` — следующую команду ритуала
//! (ADR-2026-064). Висящий снимок ревью работы коммита называет строка стража (`guard`, не в JSON).
//! Последняя строка вывода — `COMMIT OK <sha>` или `COMMIT REFUSED: <reason>`;
//! с `--format json` — объект `dacc-outcome` (модуль `outcome`): хэш коммита в
//! `data.sha` и пути в `changed` либо код, причина и исправление отказа.

use crate::code::{self, Code};
use crate::format::{self, Format};
use crate::lock::Lock;
use crate::render::Report;
use crate::{cause, git, layout, message, outcome, regen, version, work_journal};
use std::ffi::OsString;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::Duration;

mod guard;
mod next;
mod output;
pub(crate) mod paths;
mod stage;

use next::next_after;
use output::Output;
use paths::{default_paths, nested_refusal, nested_repository};

/// Сколько ждать блокировку по умолчанию.
pub(crate) const DEFAULT_TIMEOUT: Duration = Duration::from_secs(600);

/// `cargo dacc commit`.
pub fn run(args: &[OsString]) -> u8 {
    run_with(args, &String::new, &|| {}, true)
}

/// Коммит с хвостом ответа вызывающей команды: `tail` печатается перед
/// строкой `next:` и вердиктом, чтобы вердикт остался последней строкой
/// (ADR-2026-064). Хвост вычисляется после коммита.
///
/// Это внутренний вход записи журнала и `work done`: они уже держат журнальный замок, и коммит
/// не берёт его второй раз; строку о закреплении (`regen::Derived::announce_pin`) печатает сама
/// `work done`, а не он. `on_refusal` вызывается при отказе до его вердикта: откат записи
/// журнала и его строка о пропуске идут раньше вердикта, и вердикт остаётся последней строкой.
pub(crate) fn run_tailed(
    args: &[OsString],
    tail: &dyn Fn() -> String,
    on_refusal: &dyn Fn(),
) -> u8 {
    run_with(args, tail, on_refusal, false)
}

/// Общее тело `run` и `run_tailed`; `user_entry` — вход пользователя: коммит берёт журнальный
/// замок и называет, что порождённое ведёт закрепление дерева. Внутренний вход (`run_tailed`)
/// идёт уже под журнальным замком вызывающей команды и второй раз его не берёт.
fn run_with(
    args: &[OsString],
    tail: &dyn Fn() -> String,
    on_refusal: &dyn Fn(),
    user_entry: bool,
) -> u8 {
    let format = format::scan(args);
    let args = match Args::parse(args) {
        Ok(args) => args,
        Err(refusal) => {
            on_refusal();
            return refusal.print(None, format);
        }
    };
    match commit(&args, user_entry) {
        Ok((sha, paths)) => {
            let next = next_after(&args, &paths);
            outcome::committed(&sha, &paths, next.as_deref());
            // С `--format json` вывод — только исход, его печатает `main`.
            if format != Format::Json {
                print!("{}", tail());
                guard::announce(&args, user_entry, &sha, &paths);
                if let Some(next) = &next {
                    println!("next: {next}");
                }
                println!("COMMIT OK {sha}");
            }
            0
        }
        Err(refusal) => {
            on_refusal();
            refusal.print(args.log.as_deref(), format)
        }
    }
}

/// Откуда берётся сообщение коммита.
enum Message {
    /// Готовый файл (`-F`).
    File(PathBuf),
    /// Части `-m`, склеиваемые пустыми строками.
    Inline(Vec<String>),
}

impl Message {
    /// Текст сообщения; `None` — файл не читается.
    fn text(&self) -> Option<String> {
        match self {
            Message::File(path) => fs::read_to_string(path).ok(),
            Message::Inline(parts) => Some(format!("{}\n", parts.join("\n\n"))),
        }
    }
}

/// Файл сообщения `-m` в каталоге git; удаляется при выходе из коммита.
struct InlineFile(PathBuf);

impl Drop for InlineFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

struct Args {
    message: Message,
    log: Option<PathBuf>,
    timeout: Duration,
    paths: Vec<OsString>,
    /// `--no-regen`: порождённое не перепорождается, калитка судит как есть.
    no_regen: bool,
    /// `--commit-tier`: хук проходит ярус коммита, а не ярус записей
    /// (ADR-2026-077).
    commit_tier: bool,
}

impl Args {
    fn parse(args: &[OsString]) -> Result<Args, Refusal> {
        let mut message = None;
        let mut inline: Vec<String> = Vec::new();
        let mut log = None;
        let mut timeout = DEFAULT_TIMEOUT;
        let mut no_regen = false;
        let mut commit_tier = false;
        let mut rest = args;
        loop {
            match rest {
                [flag, value, tail @ ..] if flag.to_str() == Some("-F") => {
                    message = Some(PathBuf::from(value));
                    rest = tail;
                }
                [flag, value, tail @ ..] if flag.to_str() == Some("-m") => {
                    let part = value
                        .to_str()
                        .ok_or_else(|| refuse(2, code::USAGE, "-m value is not UTF-8"))?;
                    inline.push(part.to_owned());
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
                [flag, tail @ ..] if flag.to_str() == Some(regen::NO_REGEN) => {
                    no_regen = true;
                    rest = tail;
                }
                [flag, tail @ ..] if flag.to_str() == Some("--commit-tier") => {
                    commit_tier = true;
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
                        Some("-F" | "-m" | "--log" | "--timeout" | "--format")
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
        let message = message_of(message, inline)?;
        // Пустой список — пути по умолчанию; их находит commit() под блокировкой.
        Ok(Args {
            message,
            log,
            timeout,
            paths: rest.to_vec(),
            no_regen,
            commit_tier,
        })
    }
}

/// Сообщение по флагам: файл `-F` или части `-m`, одно из двух.
fn message_of(file: Option<PathBuf>, inline: Vec<String>) -> Result<Message, Refusal> {
    if file.is_some() && !inline.is_empty() {
        return Err(refuse(
            2,
            code::USAGE,
            "-m and -F are alternatives: pass the message once, as a file or as -m parts",
        ));
    }
    let required = || {
        refuse(
            2,
            code::MESSAGE_FILE_REQUIRED,
            "-F <readable message file> or -m <message> is required",
        )
    };
    match file {
        Some(path) => {
            let path = absolute(&path);
            if File::open(&path).is_err() {
                return Err(required());
            }
            Ok(Message::File(path))
        }
        None if !inline.is_empty() => Ok(Message::Inline(inline)),
        None => Err(required()),
    }
}

/// Путь от текущего каталога: команда переходит в корень репозитория.
fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

/// Отказ: код возврата, стабильный код причины и текст для вердикта.
struct Refusal {
    exit_code: u8,
    code: Code,
    reason: String,
    /// Строки вывода, относящиеся к причине; пусто — берутся из журнала.
    lines: Vec<String>,
}

fn refuse(exit_code: u8, refusal: Code, reason: impl Into<String>) -> Refusal {
    Refusal {
        exit_code,
        code: refusal,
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
        outcome::refused(self.code, &self.reason);
        match format {
            Format::Text | Format::Xml => print!(
                "{}",
                Report::new("COMMIT REFUSED", self.code, &self.reason)
                    .evidence(&lines)
                    .footer(footer)
                    .text()
            ),
            Format::Json => {
                for line in lines.iter().chain(&footer) {
                    eprintln!("{line}");
                }
            }
        }
        self.exit_code
    }
}

/// Сообщение `-m` кладётся во временный файл в каталоге git: хуки и git
/// читают сообщение файлом. Файл убирается при выходе.
fn message_file(
    repo: &git::Repo,
    message: &Message,
    text: &str,
) -> Result<(PathBuf, Option<InlineFile>), Refusal> {
    match message {
        Message::File(path) => Ok((path.clone(), None)),
        Message::Inline(_) => {
            let path = repo
                .git_dir
                .join(format!("DACC_COMMIT_MSG.{}", std::process::id()));
            fs::write(&path, text).map_err(|_| {
                refuse(
                    2,
                    code::MESSAGE_FILE_REQUIRED,
                    "the -m message cannot be written into the git directory",
                )
            })?;
            Ok((path.clone(), Some(InlineFile(path))))
        }
    }
}

/// Форма темы — по рабочему дереву, до блокировки и до первого коммита,
/// когда в индексе правил ещё нет (решение 8). Основание проверяет хук
/// commit-msg по индексу.
fn check_subject(
    root: &Path,
    text: &str,
    message_path: &Path,
    output: &Output,
) -> Result<(), Refusal> {
    let checked = message::check_dir(root, text, Some(message_path))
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
    Ok(())
}

fn commit(args: &Args, user_entry: bool) -> Result<(String, Vec<OsString>), Refusal> {
    let repo = git::Repo::discover(Path::new("."))
        .map_err(|problem| refuse(2, problem.code, problem.reason))?;
    let root = repo.root.as_path();
    // Сверка версии — до всего, что пишет: перепорождение переписало бы файлы дерева формой
    // инструмента, который с этим деревом не работает, а отказ калитки оставил бы их испорченными.
    // `--no-regen` от сверки не освобождает.
    if let Some(problem) = version::drift(root) {
        return Err(refuse(2, code::TOOL_VERSION_DRIFT, problem));
    }
    let output = Output::open(args.log.as_deref())?;

    // Явные пути проверяются на вложенные репозитории до всего остального.
    if let Some(nested) = nested_repository(root, &args.paths) {
        return Err(nested_refusal(&nested));
    }

    let text = args.message.text().ok_or_else(|| {
        refuse(
            2,
            code::MESSAGE_FILE_REQUIRED,
            "-F <readable message file> or -m <message> is required",
        )
    })?;
    let (message_path, _inline_file) = message_file(&repo, &args.message, &text)?;
    // Форма темы — по рабочему дереву, до блокировки и до первого коммита,
    // когда в индексе правил ещё нет (решение 8). Основание проверяет хук
    // commit-msg по индексу.
    check_subject(root, &text, &message_path, &output)?;

    // Журнальный замок — до замка коммита, как у записи события (порядок замков — в
    // `gate/export_lock.rs`): перепорождение ниже идёт минуты и забрало бы в коммит запись
    // параллельной команды, которой замок коммита ещё не достался (работа w-journal-race).
    let _journal = if user_entry {
        let lock = work_journal::lock(&repo, args.timeout);
        Some(lock.map_err(|problem| refuse(3, code::LOCK_NOT_ACQUIRED, problem))?)
    } else {
        None
    };
    let _lock = Lock::acquire(&repo.git_dir.join(layout::COMMIT_LOCK), args.timeout)
        .map_err(|problem| refuse(3, code::LOCK_NOT_ACQUIRED, problem))?;

    // Порождённое порождается само: перепорождение до набора путей, чтобы
    // изменённые генераторами файлы вошли и в набор по умолчанию.
    let derived = if args.no_regen {
        regen::Derived::none()
    } else {
        regen::regenerate_derived(&repo, &repo.config)
    };
    let regenerated = derived.changed.clone();
    // Без путей — изменённые и удалённые отслеживаемые файлы (под блокировкой,
    // чтобы набор не менялся между выбором и коммитом).
    let mut paths: Vec<OsString> = if args.paths.is_empty() {
        default_paths(root)
    } else {
        args.paths.clone()
    };
    regen::include(&mut paths, &regenerated);
    if args.paths.is_empty() {
        if paths.is_empty() {
            return Err(refuse(
                2,
                code::NO_PATHS_LISTED,
                "no paths listed and no modified tracked files to commit by default",
            ));
        }
        if let Some(nested) = nested_repository(root, &paths) {
            return Err(nested_refusal(&nested));
        }
    }
    regen::announce(&regenerated);
    if user_entry {
        derived.announce_pin();
    }

    // Единственный отказ калитки «атак больше точного пола» — ужесточение:
    // пол поднимается в `dacc.toml`, файл входит в коммит, попытка повторяется.
    let mut raised: Option<regen::Raised> = None;
    while let Err(refusal) = stage::attempt(root, &output, &paths, &message_path, args.commit_tier)
    {
        let found = match raised {
            None if !args.no_regen => regen::raise_floor(&repo, &output.text(), &paths),
            _ => None,
        };
        let Some(floor) = found else {
            if let Some(floor) = &raised {
                floor.restore();
            }
            return Err(refusal);
        };
        regen::include(&mut paths, &[regen::Raised::path()]);
        regen::announce(&[regen::Raised::path()]);
        raised = Some(floor);
    }
    // Действующий набор путей (явный или по умолчанию) уходит вызывающему: по
    // нему определяется следующий шаг ритуала.
    git::read(root, &["rev-parse", "--short", "HEAD"])
        .map(|sha| (sha, paths))
        .ok_or_else(|| {
            refuse(
                4,
                code::HEAD_NOT_READ,
                "commit created, but HEAD cannot be read",
            )
        })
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
        // Пустой список путей — набор по умолчанию, а не отказ разбора.
        assert!(refusal(&["-F", "Cargo.toml", "--"]).is_none());
        assert!(refusal(&["-m", "тема"]).is_none());
        let (code, reason) = refusal(&["-m", "тема", "-F", "Cargo.toml"]).unwrap();
        assert_eq!(code, 2);
        assert!(reason.contains("alternatives"), "{reason}");
    }
}
