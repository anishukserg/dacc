//! Сообщение коммита по решению 8: тема `[ТИП](область): суть`, пустая строка
//! после темы, трейлер основания из дерева коммита — `Dacc-Work: w-slug` или,
//! для коммита закрытия среза, `Dacc-Slice: s-slug` (решение 15).
//!
//! ```text
//! cargo dacc msg-check [--form-only] [--format json|text] <message>
//! cargo dacc msg-check --range <range> [--format json|text]
//! ```
//!
//! Без `--form-only` проверяется ещё и то, что каждая работа и каждый срез из
//! трейлеров есть в индексе — в дереве будущего коммита. Хук commit-msg
//! вызывает полный вариант, команда commit — только форму и до блокировки,
//! чтобы ошибка в теме не стоила прогона калитки.
//!
//! `--range` проверяет сообщение каждого коммита диапазона `git rev-list` по
//! дереву этого коммита. Диапазон задаёт вызывающий: до push те же сообщения судит
//! `push-check` (решение 83); на сервере команду зовёт только необязательный раннер
//! проекта. Без него правка на сайте GitHub, слияние кнопкой и push с `--no-verify`
//! не проверяются (ограничение `l-no-server-check`). Последняя строка вывода — `MSG-CHECK OK (<n>)` или
//! `MSG-CHECK REFUSED: <k> из <n>`; с `--format json` — объект `dacc-outcome`
//! (модуль `outcome`) с `data.checked` и `data.refused`; код и причина отказа —
//! первой проблемы сообщения.
//!
//! Правила темы — набор типов, предел длины, каталоги работ и срезов и ссылка
//! на правила коммитов продукта — берутся из настройки того же дерева, что и
//! таксономия: из индекса или из дерева проверяемого коммита (решение 20).
//! Негодная настройка — ошибка запуска, а не отказ проверки.
//!
//! Заданная в настройке `message_command` забирает форму темы себе: команда
//! проекта получает путь к файлу сообщения аргументом, и код 0 означает
//! «принято». Тогда DACC не проверяет ни тип, ни область, ни предел длины,
//! ни точку в конце, ни пустую строку после темы — и таксономии в дереве может
//! не быть вовсе. Трейлер основания остаётся за DACC: он есть, он по форме
//! `w-slug` или `s-slug`, и работа или срез лежат в том же дереве. Делегируется
//! форма, а не правило.
//!
//! Код возврата: 0 — принято; 1 — отвергнуто (причины в stderr); 2 — ошибка
//! запуска.

use crate::code::{self, Code};
use crate::config::Config;
use crate::format::{self, Format};
use crate::loosening::Judgement;
use crate::message_rules::{problems, subsystem_scopes};
use crate::outcome;
use crate::{git, inquiry, layout, loosening};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// `cargo dacc msg-check`.
pub fn run(args: &[OsString]) -> u8 {
    match parse_args(args) {
        Ok(Mode::Range { range, format }) => run_range(&range, format),
        Ok(Mode::File {
            file,
            form_only,
            format,
        }) => run_file(&file, form_only, format),
        Err(problem) => {
            eprintln!("msg-check: {problem}");
            outcome::refused(code::USAGE, &problem);
            2
        }
    }
}

/// Режим проверки: один файл сообщения или диапазон коммитов.
#[derive(Debug)]
enum Mode {
    Range {
        range: OsString,
        format: Format,
    },
    File {
        file: OsString,
        form_only: bool,
        format: Format,
    },
}

/// Разбор аргументов. `--format` допустим перед, между и после позиционных.
fn parse_args(args: &[OsString]) -> Result<Mode, String> {
    let mut format = Format::Text;
    let mut range = None;
    let mut form_only = false;
    let mut file = None;
    let mut rest = args;
    while let Some((first, tail)) = rest.split_first() {
        match first.to_str() {
            Some("--format") => {
                let value = tail
                    .first()
                    .ok_or_else(|| "--format needs `json` or `text`".to_owned())?;
                let value = value
                    .to_str()
                    .ok_or_else(|| "--format value is not UTF-8".to_owned())?;
                format = format::parse(value)?;
                rest = &tail[1..];
            }
            Some("--range") => {
                let value = tail
                    .first()
                    .ok_or_else(|| "--range needs a range".to_owned())?;
                range = Some(value.clone());
                rest = &tail[1..];
            }
            Some("--form-only") => {
                form_only = true;
                rest = tail;
            }
            Some(flag) if flag.starts_with("--") => {
                return Err(format!("unknown argument {flag}"));
            }
            _ => {
                if file.is_some() {
                    return Err("extra argument".to_owned());
                }
                file = Some(first.clone());
                rest = tail;
            }
        }
    }
    if let Some(range) = range {
        Ok(Mode::Range { range, format })
    } else if let Some(file) = file {
        Ok(Mode::File {
            file,
            form_only,
            format,
        })
    } else {
        Err("a message file or a range is required — msg-check [--form-only] <file> | --range <range>"
            .to_owned())
    }
}

/// Проверка одного файла сообщения. Принято — код 0 и молчание; отвергнуто —
/// причины в stderr; с `--format json` stdout несёт только исход `dacc-outcome`
/// (его печатает `main`): код и причина первой проблемы, её исправление.
fn run_file(file: &OsString, form_only: bool, format: Format) -> u8 {
    let Ok(text) = fs::read_to_string(file) else {
        let reason = "a readable message file is required";
        if format != Format::Json {
            eprintln!("msg-check: {reason}");
        }
        outcome::refused(code::MESSAGE_FILE_REQUIRED, reason);
        return 2;
    };
    match check_in_index(Path::new("."), &text, form_only, Some(Path::new(file))) {
        Ok(checked) if checked.problems.is_empty() => {
            outcome::data("checked", "1".to_owned());
            0
        }
        Ok(checked) => {
            eprint!("{}", checked.report());
            if let Some(first) = checked.problems.first() {
                outcome::refused(first.code, &first.text);
            }
            outcome::data("checked", "1".to_owned());
            outcome::data("refused", "1".to_owned());
            1
        }
        Err(problem) => {
            if format != Format::Json {
                eprintln!("msg-check: {problem}");
            }
            outcome::refused(code::MESSAGE_CONFIG, &problem);
            2
        }
    }
}

/// `msg-check --range`: сообщение каждого коммита диапазона — по дереву этого
/// коммита. Отказ называет коммит двенадцатью знаками хэша и темой.
fn run_range(range: &OsString, format: Format) -> u8 {
    let dir = Path::new(".");
    let Some(range) = range.to_str() else {
        eprintln!("msg-check: range is not UTF-8");
        outcome::refused(code::USAGE, "range is not UTF-8");
        return 2;
    };
    let Some(listing) = git::read(dir, &["rev-list", "--reverse", range, "--"]) else {
        eprintln!("msg-check: range {range} cannot be read");
        outcome::refused(code::USAGE, &format!("range {range} cannot be read"));
        return 2;
    };
    let commits: Vec<&str> = listing.lines().filter(|line| !line.is_empty()).collect();
    let mut refused = 0;
    for &commit in &commits {
        match check_commit(dir, commit, Judgement::History) {
            Ok(checked) if checked.problems.is_empty() => {}
            Ok(checked) => {
                refused += 1;
                let short = commit.get(..12).unwrap_or(commit);
                let subject =
                    git::read(dir, &["log", "-1", "--format=%s", commit]).unwrap_or_default();
                eprint!("{short} {}: {}", subject.trim(), checked.report());
            }
            Err(problem) => {
                eprintln!("msg-check: {commit}: {problem}");
                outcome::refused(code::MESSAGE_CONFIG, &format!("{commit}: {problem}"));
                return 2;
            }
        }
    }
    outcome::data("checked", commits.len().to_string());
    if refused == 0 {
        if format != Format::Json {
            println!("MSG-CHECK OK ({})", commits.len());
        }
        0
    } else {
        let summary = format!("{refused} of {} commits refused", commits.len());
        outcome::refused(code::MESSAGE_REFUSED, &summary);
        outcome::data("refused", refused.to_string());
        if format != Format::Json {
            println!("MSG-CHECK REFUSED: {refused} of {}", commits.len());
        }
        1
    }
}

/// Причина отказа сообщения: стабильный код и текст.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub code: Code,
    pub text: String,
}

/// Итог проверки: причины отказа и правила, по которым проверяли.
pub struct Checked {
    /// Причины отказа; пустой список — сообщение принято.
    pub(crate) problems: Vec<Problem>,
    config: Config,
    /// Вывод делегированной команды; показывается только при её отказе.
    output: String,
}

impl Checked {
    /// Текст отказа: ссылка на правила коммитов продукта и причины по одной в
    /// строке, каждая со своим кодом. Без настройки называются правила DACC, а
    /// не документ чужого реестра (решения 19 и 20).
    pub fn report(&self) -> String {
        let mut text = format!(
            "msg-check: message refused ({}):\n",
            self.config.commit_rules
        );
        for problem in &self.problems {
            text.push_str("  - [");
            text.push_str(problem.code);
            text.push_str("] ");
            text.push_str(&problem.text);
            text.push('\n');
        }
        // Вывод делегированной команды — с отступом под её причиной: за этот
        // отказ отвечает проект, и объяснить его может только он (решение 20).
        for line in self.output.lines() {
            text.push_str("    ");
            text.push_str(line);
            text.push('\n');
        }
        text
    }
}

/// Проверяет сообщение по индексу репозитория в `dir`: правила — из настройки
/// в индексе, области — из таксономии в индексе, основания — из индекса.
/// `file` — файл сообщения для делегированной команды, если он есть.
/// `Err` — проверку не из чего выполнить.
pub fn check_in_index(
    dir: &Path,
    text: &str,
    form_only: bool,
    file: Option<&Path>,
) -> Result<Checked, String> {
    let target = Subject {
        tree: "",
        place: "in the index",
        judgement: Judgement::Fresh,
    };
    check_against(dir, &target, text, form_only, file)
}

/// Проверяет сообщение по рабочему дереву в `dir`: правила и таксономия — из
/// файлов, а не из git-дерева. Применяется к форме темы до блокировки и до
/// первого коммита, когда в индексе правил ещё нет (решение 8); основание по
/// дереву здесь не проверяется — за него отвечает хук commit-msg по индексу.
pub fn check_dir(dir: &Path, text: &str, file: Option<&Path>) -> Result<Checked, String> {
    let config = Config::read_dir(dir)?;
    let scopes = fs::read(dir.join(config.taxonomy()))
        .map(|bytes| subsystem_scopes(&String::from_utf8_lossy(&bytes)))
        .unwrap_or_default();
    if scopes.is_empty() && config.message_command.is_none() {
        return Err(format!(
            "no Subsystem axis values in the working tree ({})",
            config.taxonomy()
        ));
    }
    let mut found = Vec::new();
    let mut output = String::new();
    if let Some((problem, shown)) = delegated(dir, &config, text, file)? {
        found.push(problem);
        output = shown;
    }
    found.extend(problems(text, &scopes, None, &config));
    Ok(Checked {
        problems: found,
        config,
        output,
    })
}

/// Проверяет сообщение коммита по дереву этого же коммита. Своего файла у
/// такого сообщения нет: оно взято из git. `judgement` — чьё решение: `History` — коммит диапазона
/// (`msg-check --range`, push-check), `Fresh` — коммит, который ещё создаётся (будущий коммит
/// `work done -- <пути>`): его ручки 1.2 судятся без условия закрепления.
pub fn check_commit(dir: &Path, commit: &str, judgement: Judgement) -> Result<Checked, String> {
    let text = git::read(dir, &["log", "-1", "--format=%B", commit])
        .ok_or_else(|| format!("message of commit {commit} cannot be read"))?;
    let target = Subject {
        tree: commit,
        place: &format!("in the tree of {commit}"),
        judgement,
    };
    check_against(dir, &target, &text, false, None)
}

/// Что проверяется: дерево `tree` (пустая строка — индекс, иначе ревизия), `place` называет это
/// дерево в тексте ошибки, `judgement` — чьё решение судит ослабление.
struct Subject<'a> {
    tree: &'a str,
    place: &'a str,
    judgement: Judgement,
}

/// Проверка по дереву цели.
fn check_against(
    dir: &Path,
    target: &Subject,
    text: &str,
    form_only: bool,
    file: Option<&Path>,
) -> Result<Checked, String> {
    let (tree, place) = (target.tree, target.place);
    // Правила — из того же дерева, что и таксономия: иначе правка настройки в
    // рабочей копии меняла бы вердикт для чужого дерева (решение 20).
    let config = Config::read_tree(dir, tree)?;
    let taxonomy = format!("{tree}:{}", config.taxonomy());
    let scopes = git::read(dir, &["show", &taxonomy])
        .map(|text| subsystem_scopes(&text))
        .unwrap_or_default();
    // Без таксономии DACC нечем проверять области темы, и это ошибка
    // запуска. При делегированной форме областей он не проверяет вовсе, и
    // таксономии в дереве может не быть (решение 20).
    if scopes.is_empty() && config.message_command.is_none() {
        return Err(format!(
            "no Subsystem axis values {place} ({})",
            config.taxonomy()
        ));
    }
    let in_tree = |path: &str| git::succeeds(dir, &["cat-file", "-e", &format!("{tree}:{path}")]);
    let exists: Option<&dyn Fn(&str) -> bool> = if form_only { None } else { Some(&in_tree) };
    let (mut found, mut output) = (Vec::new(), String::new());
    if let Some((problem, shown)) = delegated(dir, &config, text, file)? {
        found.push(problem);
        output = shown;
    }
    found.extend(problems(text, &scopes, exists, &config));
    if !form_only {
        found.extend(inquiry::problem(dir, tree, &config, text)?);
        found.extend(loosening::problem(
            dir,
            tree,
            &config,
            text,
            target.judgement,
        )?);
    }
    Ok(Checked {
        problems: found,
        config,
        output,
    })
}

/// Отказ делегированной команды, если она задана: команда получает путь к файлу
/// сообщения аргументом, код 0 — принято. `Ok(None)` — команда приняла
/// сообщение или её нет; `Err` — команду нечем выполнить, а это ошибка запуска,
/// а не отказ сообщения.
fn delegated(
    dir: &Path,
    config: &Config,
    text: &str,
    file: Option<&Path>,
) -> Result<Option<(Problem, String)>, String> {
    let Some(words) = config.message_command.as_deref() else {
        return Ok(None);
    };
    let (program, args) = words.split_first().ok_or_else(|| {
        format!(
            "{}: key `message_command` has an empty value",
            layout::CONFIG
        )
    })?;
    // Своего файла у сообщения из git нет — оно пишется во временный файл в
    // каталоге git и убирается за собой вместе с `written`.
    let written;
    let path = if let Some(path) = file {
        path
    } else {
        written = CheckedMessage::write(dir, text)?;
        written.path.as_path()
    };
    let out = Command::new(program)
        .current_dir(dir)
        .args(args)
        .arg(path)
        .output()
        .map_err(|error| format!("message command `{program}` did not start: {error}"))?;
    if out.status.success() {
        return Ok(None);
    }
    let code = out
        .status
        .code()
        .map_or_else(|| "signal".to_owned(), |code| code.to_string());
    let shown = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(Some((
        Problem {
            code: code::DELEGATED_REFUSED,
            text: format!("subject refused by `{}` (code {code})", words.join(" ")),
        },
        shown,
    )))
}

/// Файл сообщения для делегированной команды, когда своего файла нет: пишется в
/// каталог git и удаляется вместе со структурой.
struct CheckedMessage {
    path: PathBuf,
}

impl CheckedMessage {
    fn write(dir: &Path, text: &str) -> Result<CheckedMessage, String> {
        let git_dir = git::read(dir, &["rev-parse", "--absolute-git-dir"]).ok_or_else(|| {
            "not a git repository — the message cannot be given to the command".to_owned()
        })?;
        let path = PathBuf::from(git_dir).join(layout::CHECKED_MESSAGE);
        fs::write(&path, text)
            .map_err(|error| format!("message file {} not written: {error}", path.display()))?;
        Ok(CheckedMessage { path })
    }
}

impl Drop for CheckedMessage {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `--format` читается в любом месте; позиционные аргументы остаются на
    /// своих местах, а негодный формат — ошибка аргументов.
    #[test]
    fn args_read_format_anywhere() {
        let args = |words: &[&str]| words.iter().map(OsString::from).collect::<Vec<_>>();
        match parse_args(&args(&["--format", "json", "--range", "HEAD~1..HEAD"])).unwrap() {
            Mode::Range { range, format } => {
                assert_eq!(range, OsString::from("HEAD~1..HEAD"));
                assert_eq!(format, Format::Json);
            }
            other @ Mode::File { .. } => panic!("expected Range, got {other:?}"),
        }
        match parse_args(&args(&["--form-only", "--format", "json", "msg.txt"])).unwrap() {
            Mode::File {
                file,
                form_only,
                format,
            } => {
                assert_eq!(file, OsString::from("msg.txt"));
                assert!(form_only);
                assert_eq!(format, Format::Json);
            }
            other @ Mode::Range { .. } => panic!("expected File, got {other:?}"),
        }
        parse_args(&args(&[])).expect_err("пустые аргументы приняты");
        parse_args(&args(&["--format", "yaml", "msg.txt"])).expect_err("формат yaml принят");
    }
}
