//! `cargo dacc emit all|workspace|rules|changelog [--check]` — порождаемые файлы:
//! директивы агентов, снимок рабочего пространства, проекции правил о форме
//! дерева и заметки об обновлении в CHANGELOG.md. Записанный файл коммитится
//! обычным ритуалом; `--check` сверяет свежесть без записи.
//!
//! `emit all` — всё порождаемое разом (работа w-emit-all-regen): те же
//! генераторы, что у `commit` и `work done` ([`crate::regen::regenerate`]), а
//! потом `regen_command` проекта. Называет каждый изменённый файл и число
//! неизменённых. Файлы, которых проект не завёл, не создаются — их создаёт
//! именная команда, — кроме `AGENTS.md`, как и прежде; ответ называет, чего нет.
//! Сбой генератора или `regen_command` — отказ с именем шага: человек просил
//! именно это, и сделанное остаётся. `emit all --check` сверяет те же четыре
//! файла теми же функциями, что шаги калитки, называет все устаревшие разом и
//! ничего не пишет; `regen_command` он не запускает — чужая команда может писать
//! файлы, — и ответ говорит об этом.
//!
//! Дерево, чьё закрепление `dacc-work` старше инструмента (ADR-2026-076, работа
//! w-tool-tree-compat), порождённое ведёт версия закрепления: его читает закреплённая
//! сборка, а форма менялась между выпусками. `emit` всех видов без `--check` отказывает
//! кодом `generated-by-pin` с советом поднять закрепление и ничего не пишет; `--check`
//! отвечает, что не судит, кодом успеха ([`led_by_pin`]).
//!
//! Сверка версии идёт раньше всего, и для `--check` тоже: дерево новее инструмента, другого
//! major или ниже порога совместимости получает отказ `tool-version-drift`, а не записанные
//! файлы (иначе инструмент, не работающий с деревом, переписал бы его порождённое своей
//! формой раньше, чем отказала бы калитка).

use super::scan_args;
use crate::code;
use crate::config::Config;
use crate::format::Format;
use crate::gate::freshness::{
    changelog_fresh, directives_fresh, projections_fresh, workspace_fresh, Freshness,
};
use crate::gate::Fail;
use crate::regen::{self, Directives, Failed};
use crate::version;
use crate::work::{refused, usage, Context, Refusal};
use std::ffi::OsString;
use std::fs;
use std::path::Path;

pub(super) fn run(args: &[OsString]) -> Result<u8, Refusal> {
    const FORM: &str = "emit all|workspace|rules|changelog [--check]";
    let scan = scan_args(args, FORM)?;
    if scan.status.is_some() || scan.file.is_some() {
        return Err(usage(code::USAGE, FORM));
    }
    let text = scan.format != Format::Json;
    let Some(kind @ ("all" | "workspace" | "rules" | "changelog")) = scan.position.as_deref()
    else {
        return Err(usage(code::USAGE, FORM));
    };
    // Сверка версии — раньше всего, что пишет и что судит, и для `--check` тоже: дерево, с которым
    // инструмент не работает, не получает ни записанных файлов, ни ответа «свежо».
    if let Ok(repo) = crate::git::Repo::discover(Path::new(".")) {
        crate::work::ensure_no_drift(&repo)?;
        if let Some(answer) = led_by_pin(&repo, kind, scan.check, text) {
            return answer;
        }
    }
    match kind {
        "workspace" => return workspace(scan.check),
        "rules" => return crate::rules_emit::run(scan.check),
        "changelog" => return crate::changelog_emit::run(scan.check),
        _ => {}
    }
    let context = Context::open()?;
    if scan.check {
        return check_all(&context.repo.root, &context.repo.config, text);
    }
    let done = regen::regenerate(&context.repo, &context.repo.config, Directives::Create);
    // Названы и файлы, записанные до сбоя: они остаются в дереве.
    regen::announce(&done.changed);
    if !done.failed.is_empty() {
        return Err(refused(code::REGEN_FAILED, failures(&done.failed)));
    }
    if text {
        println!(
            "emit all: {} changed, {} unchanged",
            done.changed.len(),
            done.unchanged
        );
        for line in &done.absent {
            println!("{line}");
        }
    }
    Ok(0)
}

/// Ответ `emit <вид>` на дерево старше инструмента: без `--check` — отказ `generated-by-pin`,
/// с `--check` — «не сужу» и успех; `None` — дерево не такое.
fn led_by_pin(
    repo: &crate::git::Repo,
    kind: &str,
    check: bool,
    text: bool,
) -> Option<Result<u8, Refusal>> {
    let pinned = version::older_tree(&repo.root)?;
    let follows = pinned.follows();
    if check {
        if text {
            println!("emit {kind} --check: not judged: the generated files {follows}");
        }
        return Some(Ok(0));
    }
    Some(Err(refused(
        code::GENERATED_BY_PIN,
        format!("emit {kind}: the generated files {follows}; the tool writes none of them"),
    )))
}

/// Причина отказа: каждый сбойный шаг с его причиной в одну строку.
fn failures(failed: &[Failed]) -> String {
    let steps: Vec<String> = failed
        .iter()
        .map(|failure| format!("{}: {}", failure.step, one_line(&failure.reason)))
        .collect();
    let count = steps.len();
    format!(
        "emit all: {count} step{} failed — {}; the files written before it are kept",
        if count == 1 { "" } else { "s" },
        steps.join("; ")
    )
}

/// Последние строки сообщения в одну строку: чужая команда может ответить
/// страницей, а причина отказа — одна строка вердикта.
fn one_line(text: &str) -> String {
    const LINES: usize = 5;
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let cut = lines.len().saturating_sub(LINES);
    let tail = lines[cut..].join(" | ");
    if cut > 0 {
        format!("… {tail}")
    } else {
        tail
    }
}

/// `emit all --check`: директивы, снимок, проекции и `CHANGELOG.md` теми же
/// функциями, что шаги калитки; ничего не пишет и `regen_command` не запускает.
/// Устаревшие названы все сразу, код отказа — код первого из них.
fn check_all(root: &Path, config: &Config, text: bool) -> Result<u8, Refusal> {
    // `emit all` создаёт `AGENTS.md`, поэтому его отсутствие — устаревшее, а не
    // «нет предмета», как у калитки.
    let directives = if root.join("AGENTS.md").is_file() {
        directives_fresh(root, config)
    } else {
        Err(Fail {
            step: "directives: AGENTS.md is missing — run cargo dacc emit all".to_owned(),
            refusal: code::DIRECTIVES_STALE,
            exit_code: 1,
        })
    };
    let workspace = format!("{}/{}", config.doc, crate::workspace::FILE);
    let parts = [
        ("AGENTS.md", directives),
        (workspace.as_str(), workspace_fresh(root, config)),
        ("rule projections", projections_fresh(root, config)),
        (crate::changelog_emit::FILE, changelog_fresh(root, config)),
    ];
    let (mut fresh, mut absent, mut stale) = (Vec::new(), Vec::new(), Vec::new());
    for (name, outcome) in parts {
        match outcome {
            Ok(Freshness::Fresh) => fresh.push(name),
            Ok(Freshness::NoSubject(_)) => absent.push(name),
            Err(fail) => stale.push(fail),
        }
    }
    if let Some(first) = stale.first() {
        let reason = match stale.as_slice() {
            [only] => only.step.clone(),
            many => {
                let steps: Vec<&str> = many.iter().map(|fail| fail.step.as_str()).collect();
                format!(
                    "{} generated parts are stale: {}",
                    many.len(),
                    steps.join("; ")
                )
            }
        };
        return Err(refused(first.refusal, reason));
    }
    if text {
        println!("emit all --check: fresh: {}", fresh.join(", "));
        if !absent.is_empty() {
            println!(
                "not checked: {} (the project has no such file or block)",
                absent.join(", ")
            );
        }
        if config.regen_command.is_some() {
            println!(
                "regen_command is not run by --check: it may write files, so the files it makes are not compared"
            );
        }
    }
    Ok(0)
}

/// `emit workspace [--check]` — снимок рабочего пространства (решение 56).
/// Журнал не сворачивается: снимок от него не зависит.
fn workspace(check: bool) -> Result<u8, Refusal> {
    let repo = crate::git::Repo::discover(Path::new("."))
        .map_err(|problem| usage(problem.code, problem.reason))?;
    let text = crate::workspace::render(&repo.root)
        .map_err(|problem| refused(code::WORKSPACE_NOT_READ, problem))?;
    let path = crate::workspace::path(&repo.root, &repo.config);
    let shown = format!("{}/{}", repo.config.doc, crate::workspace::FILE);
    if check {
        let committed = fs::read_to_string(&path).unwrap_or_default();
        if committed != text {
            return Err(refused(
                code::WORKSPACE_STALE,
                format!("{shown} is stale: run cargo dacc emit workspace"),
            ));
        }
        println!("{shown} is fresh");
        return Ok(0);
    }
    let written = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&path, text));
    written
        .map_err(|error| refused(code::FILE_NOT_READ, format!("{shown} not written: {error}")))?;
    println!("{shown} written");
    crate::outcome::changed(&shown);
    Ok(0)
}

/// Слова через запятую, перенесённые по ширине строки с отступом `indent`.
fn wrap(words: &[&str], indent: &str, width: usize) -> String {
    let mut lines = vec![indent.to_owned()];
    for (index, word) in words.iter().enumerate() {
        let token = if index + 1 == words.len() {
            (*word).to_owned()
        } else {
            format!("{word},")
        };
        let current = lines.last_mut().expect("строка есть всегда");
        let started = current.len() > indent.len();
        if started && current.len() + 1 + token.len() > width {
            lines.push(format!("{indent}{token}"));
        } else {
            if started {
                current.push(' ');
            }
            current.push_str(&token);
        }
    }
    lines.join("\n")
}

/// Текст директивы агентов: навигация, ритуалы и что отвечают команды.
/// Правила коммитов продукта берутся из настройки, а не повторяются руками.
pub(crate) fn directives(config: &Config) -> String {
    let mut out = String::from(
        "# Agent directives\n\n\
         Generated by `cargo dacc emit all`; `cargo dacc emit all --check` verifies\n\
         this file is fresh. Do not edit it by hand — the generator is the source.\n\n\
         ## Navigation\n\n\
         - `cargo dacc status [--format json]` — where you are in one call: works\n\
         \x20 and claims in flight, stale generated files, rule violations, slices\n\
         \x20 to close, and the one next command. Start here.\n\
         - `cargo dacc map [--format json]` — the registry map: thrusts, slices,\n\
         \x20 works with journal states, and counters.\n\
         - `cargo dacc where --file <path> [--format json]` — a place in code: its\n\
         \x20 `#[doc_anchor]` markup, the documents citing it, the related works.\n",
    );
    // Виды `ls` берутся из таблицы видов: новый вид попадает в директиву сам.
    let kinds: Vec<&str> = super::KINDS.iter().map(|(_, dir)| *dir).collect();
    out.push_str(&format!(
        "- `cargo dacc ls <kind> [--status <status>]`, `show <id>`, `refs <id>` and\n\
         \x20 `find <text>` — a record of the registry, not a search of the tree: a\n\
         \x20 kind listed with statuses, a record with its fields, its links in and\n\
         \x20 out, a search over records; `--format json` on each. Kinds of `ls`:\n\
         {}.\n",
        wrap(&kinds, "  ", 76)
    ));
    out.push_str(
        "- `cargo dacc work state [<w-slug>]` and `cargo dacc metrics` — work states\n\
         \x20 and counters from the journal fold.\n\
         - `show`, `refs`, `find`, `brief`, `where`, `digest` and `run` answer in at\n\
         \x20 most 8 KB; a cut answer ends with `shown X of Y` and names how to get\n\
         \x20 the rest. Narrow the query before reaching for `--full`; `run` has\n\
         \x20 none: read its log with `cargo dacc digest <log> --full`.\n\n\
         ## Rituals\n\n\
         - Every change has a basis in the plan: a work item with an origin.\n\
         - `cargo dacc work next [--format json]` admits the next task under the\n\
         \x20 journal lock and writes its `started` event; the `verification_capacity`\n\
         \x20 setting refuses overflow with the `wip-limit` code.\n\
         - Commits go through `cargo dacc commit -F <message-file> -- <paths>`: the\n\
         \x20 subject is `[TYPE](scope): summary`, and the trailer is\n\
         \x20 `Dacc-Work: w-slug`.\n\
         - A defect fix takes the origin `WorkOrigin::Defect { specification,\n\
         \x20 violated }` — no `limitation!` record is needed (that record is for\n\
         \x20 limitations you want listed): `cargo dacc work new <w-slug> --origin\n\
         \x20 defect --rfc <rfc-slug> --violated \"<the broken promise>\" …`.\n\
         - A work grown from an `intake!` record takes `--origin request --intake\n\
         \x20 <i-slug>`; an intake with outcome `BecameWork` must point back at that\n\
         \x20 work, or the registry does not compile.\n\
         - `cargo dacc work land <w-slug>` lands with a proof on the tree; a defect\n\
         \x20 fix — the Defect or Divergence origin — or an irreversible change lands\n\
         \x20 only with `--red-before <test>`; `--mutation-proof <check>` and\n\
         \x20 `--anti-vacuum <subject>` state the other anti-vacuous proofs.\n\
         - `cargo dacc rules [--format json]` judges the shape rules of every\n\
         \x20 member as the gate step does, without a build or any other step: the\n\
         \x20 full list of violations by member, exit 1 with a code on any violation\n\
         \x20 or a stale projection. Graph measures are judged when the registry\n\
         \x20 compiles, not by this command.\n\
         - `cargo dacc digest <file|directory> [--format json]` reads an existing\n\
         \x20 cargo log — a saved --message-format=json or --message-format=short\n\
         \x20 run, the output of cargo test or cargo nextest run, a gate step log, a\n\
         \x20 CI log — and runs nothing: each distinct code and text once with the\n\
         \x20 places and a count (×N, at three places, +K more), failed tests\n\
         \x20 by name with the panic place (a nextest outcome without a panic, such\n\
         \x20 as TIMEOUT or SIGKILL, by its cause), passed by count, and no word\n\
         \x20 about tests when the log names none; the source line and the suppressed\n\
         \x20 count are always named; exit 1 when the log names errors or failed\n\
         \x20 tests, exit 2 when a non-empty log holds no recognized structure.\n\
         - `cargo dacc run <test|clippy|check|build|doc|nextest> [cargo args]\n\
         \x20 [--format json]` — cargo in one call: the first line names the log, the\n\
         \x20 full log is kept in the build directory, and the answer is the digest and\n\
         \x20 the log path. Cargo decides the exit code: 0 on success, 1 on failure,\n\
         \x20 2 on refusal.\n\
         - `cargo dacc sweep [--dry-run] [--format json]` — sweeps the build\n\
         \x20 directories of the project by the usage journal of dacc\'s own builds:\n\
         \x20 entries not used within `sweep_keep_days` days go, `--dry-run` only\n\
         \x20 lists them; off without the key in dacc.toml (exit 2).\n\
         - A landable review names a commit of the history: commit the content,\n\
         \x20 have the `review!` name that commit as its `reviewed` commit (the tree\n\
         \x20 is the same), commit the record, then `cargo dacc work done <w-slug>\n\
         \x20 -m <text>` without paths lands a commit that carries only the journal.\n\
         \x20 A review naming a commit outside the history of the landing commit is\n\
         \x20 refused with `review-not-durable`.\n\
         - `cargo dacc review snapshot <w-slug>` only pins the uncommitted working\n\
         \x20 tree for the reviewer to read, under `refs/dacc/reviewed/<w-slug>`: the\n\
         \x20 snapshot is dangling and cannot be landed — commit the content and have\n\
         \x20 the review name that commit (the tree is the same). Landing or dropping\n\
         \x20 the work removes the ref.\n\
         - A slice closes on its outcome: `cargo dacc slice close <s-slug>`.\n\n\
         ## Product settings\n\n",
    );
    out.push_str(&format!(
        "- Commit types: {}.\n",
        config.commit_types.join(", ")
    ));
    out.push_str(&format!(
        "- Subject limit: {} characters.\n",
        config.subject_limit
    ));
    out.push_str(&format!("- Commit rules: {}.\n", config.commit_rules));
    out
}
