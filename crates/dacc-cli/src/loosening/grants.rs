//! Одобрение расширений прав историей (ADR-2026-061, работа w-admission-loosen,
//! l-admission-self-grant): право, выданное коммитом, в силе, только если этот
//! коммит приземлён профилем с правом. Иначе профиль выдал бы себе право
//! коммитом A, который ему не приземлить, и пользовался бы им в коммите B.

use crate::config::Config;
use crate::git;
use dacc_journal::{format, Event, Kind};
use std::collections::HashSet;
use std::path::Path;

/// Расширение прав, которое никто с правом не приземлил.
pub(crate) struct Unlanded {
    pub(crate) commit: String,
    /// Работа по трейлеру `Dacc-Work` коммита; `<w-slug>`, если трейлера нет.
    pub(crate) work: String,
    pub(crate) knob: String,
}

/// Самое раннее в истории `at` расширение прав, не одобренное приземлением
/// (см. `access::admission::rights_in_force`). Одобрено: корневой коммит;
/// коммит не младше того, что впервые внёс событие журнала (до журнала
/// приземлять было нечем); коммит, равный границе `cutoff` или её предок;
/// коммит с приземлением `commit = <хэш>` в журнале дерева `at`; коммит, сам
/// внёсший `commit = "self"`. Перенос самой границы — такая же выдача и
/// одобряется так же, поэтому неприземлённый перенос ничего не одобряет.
///
/// Выдача прав профилю `profile` ограничивает только исполнителя этого
/// профиля: право чужого профиля им не используется, и отказ по нему не
/// должен мешать приземлить именно тот коммит, который такую выдачу одобряет.
/// Перенос границы касается всех профилей. `Err` — историю не прочитать:
/// гарантия не молчит там, где не может проверить.
pub(crate) fn unlanded_grant(
    dir: &Path,
    at: &str,
    config: &Config,
    cutoff: Option<&str>,
    profile: Option<&str>,
) -> Result<Option<Unlanded>, String> {
    let admission = format!("{}/admission/", config.doc);
    let log = git::read(
        dir,
        &[
            "log",
            "--format=%H",
            "--full-history",
            "--no-merges",
            "--reverse",
            at,
            "--",
            &admission,
            crate::layout::CONFIG,
        ],
    )
    .ok_or_else(|| format!("the history of {at} cannot be read"))?;
    let commits: Vec<&str> = log.lines().collect();
    if commits.is_empty() {
        return Ok(None);
    }
    let landed = landed_commits(dir, at, config);
    let journal = journal_paths(config);
    let first_event = {
        let mut args = vec!["log", "--format=%H", "--reverse", at, "--"];
        args.extend(journal.iter().map(String::as_str));
        git::read(dir, &args).and_then(|out| out.lines().next().map(str::to_owned))
    };
    for commit in commits {
        let knobs = super::grant_knobs(dir, commit, config)?;
        let own = profile.map(|profile| format!("admission {profile}:"));
        let Some(knob) = knobs.iter().find(|knob| {
            knob.starts_with(super::cutoff::KEY)
                || own.as_deref().is_some_and(|own| knob.starts_with(own))
        }) else {
            continue;
        };
        let up_to = |boundary: Option<&str>| {
            boundary.is_some_and(|boundary| {
                git::succeeds(dir, &["merge-base", "--is-ancestor", commit, boundary])
            })
        };
        let before_journal = up_to(first_event.as_deref()) || up_to(cutoff);
        if landed.contains(commit) || before_journal || self_landed(dir, commit, &journal) {
            continue;
        }
        return Ok(Some(Unlanded {
            commit: commit.to_owned(),
            work: work_of(dir, commit),
            knob: knob.clone(),
        }));
    }
    Ok(None)
}

/// Пути журнала для истории: запись и файлы событий каталога.
fn journal_paths(config: &Config) -> Vec<String> {
    vec![
        config.journal_file(),
        format!(":(glob){}/**/*.toml", config.journal_dir()),
    ]
}

/// Коммит внёс приземление `commit = "self"` в журнал. Читается правка самого
/// коммита (`show`), а не последний коммит истории, тронувший журнал (`log -1`):
/// иначе любое приземление `self` в прошлом одобряло бы все коммиты после него.
fn self_landed(dir: &Path, commit: &str, journal: &[String]) -> bool {
    let mut args = vec![
        "show",
        "--no-color",
        "--no-textconv",
        "-U0",
        "--format=",
        commit,
        "--",
    ];
    args.extend(journal.iter().map(String::as_str));
    git::read(dir, &args).is_some_and(|diff| diff.lines().any(|line| line == "+commit = \"self\""))
}

/// Работа коммита по его трейлеру `Dacc-Work`.
fn work_of(dir: &Path, commit: &str) -> String {
    git::read(dir, &["log", "-1", "--format=%B", commit])
        .and_then(|body| {
            body.lines().find_map(|line| {
                line.strip_prefix("Dacc-Work:")
                    .map(|work| work.trim().to_owned())
            })
        })
        .filter(|work| !work.is_empty())
        .unwrap_or_else(|| "<w-slug>".to_owned())
}

/// Коммиты, приземлённые событиями журнала в дереве `at` (запись и файлы).
fn landed_commits(dir: &Path, at: &str, config: &Config) -> HashSet<String> {
    journal_events(dir, at, config)
        .into_iter()
        .filter_map(|event| match event.kind {
            Kind::Landed { commit, .. } if !commit.is_empty() => Some(commit),
            _ => None,
        })
        .collect()
}

/// События журнала в дереве ревизии `at`: запись `journal.toml` и файлы
/// прежнего каталога. Нечитаемая запись или файл событий не даёт; ревизии
/// без журнала — пусто. Так журнал читают и приземления в истории, и калитка
/// по диапазону коммитов (работа w-gate-landing-recheck).
pub(crate) fn journal_events(dir: &Path, at: &str, config: &Config) -> Vec<Event> {
    let mut events: Vec<Event> = Vec::new();
    let file = config.journal_file();
    if let Some(text) = git::read(dir, &["show", &format!("{at}:{file}")]) {
        if let Ok(records) = format::parse_events(&text) {
            events.extend(
                records
                    .iter()
                    .enumerate()
                    .filter_map(|(index, record)| Event::from_entry(record, index).ok()),
            );
        }
    }
    let journal = config.journal_dir();
    let listing = git::read(dir, &["ls-tree", "-r", "--name-only", at, "--", &journal]);
    for path in listing.unwrap_or_default().lines() {
        let Some(relative) = path.strip_prefix(&format!("{journal}/")) else {
            continue;
        };
        if !relative.ends_with(".toml") {
            continue;
        }
        if let Some(text) = git::read(dir, &["show", &format!("{at}:{path}")]) {
            events.extend(dacc_journal::parse_event(relative, &text).ok());
        }
    }
    events
}
