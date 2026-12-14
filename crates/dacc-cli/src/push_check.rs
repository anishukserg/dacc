//! `cargo dacc push-check [<remote>] [--tip <rev>] [--format json]`: проверка до
//! push (решение 83). Всё тяжёлое, что раньше делал хук pre-push при открытом
//! соединении, делается здесь заранее: сообщение каждого коммита (основание,
//! Dacc-Loosen), перепроверка приземлений журнала, внешние имена в истории и
//! cargo-deny по свежей базе на дереве вершины. Чисто — вердикт по sha и версии
//! инструмента в `.git/dacc-push-verdicts`; хук pre-push проверяет только их
//! наличие. Других писателей вердиктов нет. Любая проблема — отказ, вердикты не
//! пишутся.
//!
//! Диапазон — вершина минус всё, что есть в ветках этого репозитория на
//! удалённом (`--remotes=<remote>`). Повторный запуск судит только коммиты без
//! вердикта текущей версии; вердикт вершины включает cargo-deny, поэтому её
//! зависимости при вердикте не гоняются снова.

mod deny;
mod names;
pub(crate) mod verdicts;

use crate::format::{self, Format};
use crate::{code, gate, git, layout, message, outcome, version};
use std::ffi::OsString;
use std::path::Path;

/// Потолок текста проблем в ответе: весь ответ команды укладывается в 8 КБ.
const PROBLEM_BYTES: usize = 6000;

/// Разобранные аргументы.
struct Args {
    remote: Option<String>,
    tip: String,
}

fn parse_args(args: &[OsString]) -> Result<Args, String> {
    let mut remote = None;
    let mut tip = "HEAD".to_owned();
    let mut rest = args;
    while let Some((first, tail)) = rest.split_first() {
        let word = first.to_str().ok_or("an argument is not UTF-8")?;
        rest = tail;
        match word {
            "--format" | "--tip" => {
                let value = rest
                    .first()
                    .and_then(|value| value.to_str())
                    .ok_or_else(|| format!("{word} needs a value"))?;
                rest = &rest[1..];
                if word == "--tip" {
                    tip = value.to_owned();
                } else {
                    format::parse(value)?;
                }
            }
            flag if flag.starts_with("--") => return Err(format!("unknown argument {flag}")),
            name if remote.is_none() => remote = Some(name.to_owned()),
            _ => return Err("extra argument".to_owned()),
        }
    }
    Ok(Args { remote, tip })
}

/// Удалённый репозиторий: названный, иначе upstream текущей ветки, иначе
/// единственный. Названный, которого нет в настройке, — отказ: опечатка не
/// должна превращаться в проверку всей истории.
fn resolve_remote(repo: &git::Repo, given: Option<String>) -> Result<String, String> {
    let listing = git::read(&repo.root, &["remote"]).unwrap_or_default();
    let remotes: Vec<&str> = listing.lines().filter(|name| !name.is_empty()).collect();
    if let Some(name) = given {
        return if remotes.contains(&name.as_str()) {
            Ok(name)
        } else {
            Err(format!(
                "remote {name} is not configured (remotes: {})",
                remotes.join(", ")
            ))
        };
    }
    let upstream = git::read(&repo.root, &["symbolic-ref", "-q", "HEAD"])
        .and_then(|head| {
            git::read(
                &repo.root,
                &["for-each-ref", "--format=%(upstream:remotename)", &head],
            )
        })
        .filter(|name| remotes.contains(&name.as_str()));
    match (upstream, remotes.as_slice()) {
        (Some(name), _) => Ok(name),
        (None, [only]) => Ok((*only).to_owned()),
        _ => Err(format!(
            "the remote is not clear (remotes: {}) — name it: cargo dacc push-check <remote>",
            if remotes.is_empty() {
                "none"
            } else {
                listing.as_str()
            }
        )),
    }
}

/// `cargo dacc push-check`.
pub fn run(args: &[OsString]) -> u8 {
    let format = format::scan(args);
    let refuse = |code, reason: &str| {
        eprintln!("push-check: {reason}");
        outcome::refused(code, reason);
        2
    };
    let args = match parse_args(args) {
        Ok(args) => args,
        Err(problem) => return refuse(code::USAGE, &problem),
    };
    let repo = match git::Repo::discover(Path::new(".")) {
        Ok(repo) => repo,
        Err(problem) => return refuse(problem.code, &problem.reason),
    };
    let remote = match resolve_remote(&repo, args.remote) {
        Ok(remote) => remote,
        Err(problem) => return refuse(code::PUSH_REMOTE_UNKNOWN, &problem),
    };
    let Some(tip) = git::read(
        &repo.root,
        &["rev-parse", "--verify", &format!("{}^{{commit}}", args.tip)],
    ) else {
        return refuse(
            code::REVISION_NOT_COMMIT,
            &format!("{} is not a commit", args.tip),
        );
    };
    check(&repo, &remote, &tip, format)
}

fn check(repo: &git::Repo, remote: &str, tip: &str, format: Format) -> u8 {
    let current = version::tool_version();
    let known = verdicts::read(&repo.common_dir, &current);
    let base = vec![
        tip.to_owned(),
        "--not".to_owned(),
        format!("--remotes={remote}"),
    ];
    let listed = |range: &[String]| {
        let mut args = vec!["rev-list", "--reverse"];
        args.extend(range.iter().map(String::as_str));
        git::read(&repo.root, &args)
    };
    let Some(all) = listed(&base) else {
        let reason = format!("the range of {tip} cannot be read");
        eprintln!("push-check: {reason}");
        outcome::refused(code::PUSH_CHECK_REFUSED, &reason);
        return 2;
    };
    let all: Vec<String> = all.lines().map(str::to_owned).collect();
    // Судится диапазон без коммитов с вердиктом: проверка одного коммита от
    // родителя не зависит от того, судился ли предок.
    let (done, fresh): (Vec<String>, Vec<String>) =
        all.iter().cloned().partition(|sha| known.contains(sha));
    let mut range = base;
    range.extend(done);
    outcome::data("remote", format::string(remote));
    outcome::data("range", all.len().to_string());
    outcome::data("checked", fresh.len().to_string());
    if fresh.is_empty() {
        println_text(
            format,
            &format!(
                "PUSH-CHECK OK: {} commit(s) to push, all have verdicts of version {current}",
                all.len()
            ),
        );
        return 0;
    }
    let mut problems = Vec::new();
    let mut notes = Vec::new();
    problems.extend(message_problems(repo, &fresh));
    problems.extend(
        gate::recheck_range(repo, range.clone(), tip)
            .into_iter()
            .map(|line| format!("journal landing recheck: {line}")),
    );
    let list = repo.common_dir.join("info").join(layout::EXTERNAL_NAMES);
    let names = gate::read_external_names(&list);
    if names.is_empty() {
        notes.push(format!(
            "external name list {} is empty or not set — history was not checked for external names",
            list.display()
        ));
    } else {
        problems.extend(names::history_problems(repo, range, tip, &names));
    }
    if fresh.iter().any(|sha| sha == tip) {
        match deny::dependencies(repo, tip) {
            Ok(note) => notes.extend(note),
            Err(lines) => problems.extend(lines),
        }
    }
    for note in &notes {
        eprintln!("push-check: {note}");
    }
    if !problems.is_empty() {
        let summary = format!(
            "{} problem(s) in {} commit(s) to check",
            problems.len(),
            fresh.len()
        );
        println_text(format, &format!("PUSH-CHECK REFUSED: {summary}"));
        eprint!("{}", capped(&problems));
        outcome::refused(code::PUSH_CHECK_REFUSED, &summary);
        return 1;
    }
    if let Err(problem) = verdicts::record(&repo.common_dir, &current, &fresh) {
        let reason = format!("the verdicts cannot be written: {problem}");
        eprintln!("push-check: {reason}");
        outcome::failed(code::PUSH_VERDICT_NOT_WRITTEN, &reason);
        return 2;
    }
    println_text(
        format,
        &format!(
            "PUSH-CHECK OK: {} commit(s) checked, verdicts of version {current} recorded",
            fresh.len()
        ),
    );
    0
}

fn println_text(format: Format, line: &str) {
    if format != Format::Json {
        println!("{line}");
    }
}

/// Сообщения коммитов: основание и ослабление правил (`message::check_commit`).
fn message_problems(repo: &git::Repo, commits: &[String]) -> Vec<String> {
    let mut found = Vec::new();
    for commit in commits {
        let short = commit.get(..12).unwrap_or(commit);
        match message::check_commit(&repo.root, commit) {
            Ok(checked) if checked.problems.is_empty() => {}
            Ok(checked) => {
                let subject = git::read(&repo.root, &["log", "-1", "--format=%s", commit])
                    .unwrap_or_default();
                found.push(format!(
                    "{short} {subject}: {}",
                    checked.report().trim_end()
                ));
            }
            Err(problem) => found.push(format!("{short}: {problem}")),
        }
    }
    found
}

/// Строки проблем, обрезанные до потолка с указанием, сколько не показано.
fn capped(problems: &[String]) -> String {
    let mut text = String::new();
    let mut shown = 0;
    for problem in problems {
        if text.len() + problem.len() > PROBLEM_BYTES {
            break;
        }
        text.push_str(problem);
        text.push('\n');
        shown += 1;
    }
    if shown < problems.len() {
        text.push_str(&format!(
            "shown {shown} of {} problem(s); fix them and run the command again\n",
            problems.len()
        ));
    }
    text
}
