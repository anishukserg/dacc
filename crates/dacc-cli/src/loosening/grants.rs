//! Одобрение расширений прав историей (ADR-2026-061, работа w-admission-loosen,
//! l-admission-self-grant): право, выданное коммитом, в силе, только если этот
//! коммит приземлён профилем с правом. Иначе профиль выдал бы себе право
//! коммитом A, который ему не приземлить, и пользовался бы им в коммите B.
//!
//! Коммит приземлён, когда его покрывает приземление журнала (работа
//! w-grant-landed-by-work, ADR-2026-079): событие landed называет его хэшем, либо
//! это приземление `self`, внесённое им самим, либо его трейлер `Dacc-Work`
//! называет работу этого приземления, а он достижим из родителя приземляемого
//! коммита ([`crate::work_range::covers`]). Ритуал решения 79 кладёт выдачу в более
//! ранний коммит работы, а приземление — в коммит одного журнала `commit = "self"`.

use super::{admission, changed_between, cutoff, Sides};
use crate::config::Config;
use crate::git::{self, Repo};
use crate::landings::Landings;
use crate::work_range;
use dacc_journal::{format, Event, Evidence, Kind, SELF_COMMIT};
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
/// коммит, покрытый приземлением в журнале дерева `at` ([`covered`]). Перенос самой
/// границы — такая же выдача и одобряется так же, поэтому неприземлённый перенос
/// ничего не одобряет.
///
/// Судится каждый коммит истории `at`, тронувший записи допуска или настройку,
/// слияния тоже (`--full-history`, как у `gate::journal_through`). Слияние расширяет
/// права, только если расширяет их против каждого из родителей: что есть в одном из
/// них, слияние наследует, а коммит, внёсший это, судится сам. Поэтому слияние, чьё
/// значение равно значению одного из родителей, ничего не вносит, а правка при
/// разрешении слияния — выдача слияния.
///
/// Выдача прав профилю `profile` ограничивает только исполнителя этого
/// профиля: право чужого профиля им не используется, и отказ по нему не
/// должен мешать приземлить именно тот коммит, который такую выдачу одобряет.
/// Перенос границы касается всех профилей. `Err` — историю не прочитать:
/// гарантия не молчит там, где не может проверить.
pub(crate) fn unlanded_grant(
    repo: &Repo,
    at: &str,
    cutoff: Option<&str>,
    profile: Option<&str>,
) -> Result<Option<Unlanded>, String> {
    let (dir, config) = (repo.root.as_path(), &repo.config);
    let records = format!("{}/admission/", config.doc);
    let log = git::read(
        dir,
        &[
            "log",
            "--format=%H",
            "--full-history",
            "--reverse",
            at,
            "--",
            &records,
            crate::layout::CONFIG,
        ],
    )
    .ok_or_else(|| format!("the history of {at} cannot be read"))?;
    let commits: Vec<&str> = log.lines().collect();
    if commits.is_empty() {
        return Ok(None);
    }
    let first_event = {
        let journal = journal_paths(config);
        let mut args = vec!["log", "--format=%H", "--reverse", at, "--"];
        args.extend(journal.iter().map(String::as_str));
        git::read(dir, &args).and_then(|out| out.lines().next().map(str::to_owned))
    };
    // Журнал и приземления `self` читаются, когда до них дошёл первый неодобренный иначе коммит.
    let mut landings: Option<Landings> = None;
    for commit in commits {
        let Some(knob) = widened(dir, commit, config, profile)? else {
            continue;
        };
        let up_to = |boundary: Option<&str>| {
            boundary.is_some_and(|boundary| {
                git::succeeds(dir, &["merge-base", "--is-ancestor", commit, boundary])
            })
        };
        if up_to(first_event.as_deref()) || up_to(cutoff) {
            continue;
        }
        let landings = landings.get_or_insert_with(|| Landings::read(dir, at, config));
        if covered(repo, landings, commit) {
            continue;
        }
        return Ok(Some(Unlanded {
            commit: commit.to_owned(),
            work: work_range::trailer_work(dir, commit).unwrap_or_else(|| "<w-slug>".to_owned()),
            knob,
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

/// Ручка, которой коммит расширяет права сам: перенос границы или право профиля `profile`
/// против каждого из родителей. У корневого коммита родителей нет, и расширять не с чего.
/// Слияние сравнивается с каждым родителем отдельно: расширенное против одного из них и
/// равное другому — наследство, и его внёс коммит истории, который судится сам.
fn widened(
    dir: &Path,
    commit: &str,
    config: &Config,
    profile: Option<&str>,
) -> Result<Option<String>, String> {
    let own = profile.map(|profile| format!("admission {profile}:"));
    let mut first = None;
    for parent in git::parents(dir, commit) {
        let knobs = grant_knobs(dir, commit, &parent, config)?;
        let Some(knob) = knobs.into_iter().find(|knob| {
            knob.starts_with(cutoff::KEY) || own.as_deref().is_some_and(|own| knob.starts_with(own))
        }) else {
            return Ok(None);
        };
        first.get_or_insert(knob);
    }
    Ok(first)
}

/// Расширения прав профилей и переносы границы одобренных выдач в коммите `commit`
/// относительно его родителя `parent`; пусто — против этого родителя коммит права не
/// расширяет.
fn grant_knobs(
    dir: &Path,
    commit: &str,
    parent: &str,
    config: &Config,
) -> Result<Vec<String>, String> {
    let sides = Sides {
        dir,
        now: commit,
        parent,
    };
    let changed = changed_between(dir, parent, commit)?;
    let mut out = admission::knobs(&sides, config, &changed);
    if changed.iter().any(|path| path == crate::layout::CONFIG) {
        // Настройка давней ревизии могла не разбираться (ключ, переименованный
        // позже): такая ревизия границы не задаёт.
        if let (Ok(old), Ok(new)) = (
            Config::read_tree(dir, parent),
            Config::read_tree(dir, commit),
        ) {
            out.extend(cutoff::knobs(dir, &old, &new));
        }
    }
    Ok(out)
}

/// Журнал покрывает коммит `commit` приземлением: событие landed называет его хэшем; это
/// приземление `self`, внесённое им самим; либо он несёт трейлер работы приземления и лежит
/// среди её коммитов до приземления ([`work_range::covers`]).
///
/// Коммиты работы покрывает лишь приземление, судившее их все (`land_rights`): с доказательством
/// калитки, с исполнителем и не начальное. Начальное судит ослабление одного приземляемого
/// коммита: выдачи, которые оно утверждает, лежат до него и одобрены границей; приземление без
/// исполнителя и восстановленное из истории права не судило вовсе. Они покрывают коммит, который
/// называют, и больше ничего.
fn covered(repo: &Repo, landings: &Landings, commit: &str) -> bool {
    let root = repo.root.as_path();
    let own = work_range::trailer_work(root, commit);
    landings.events().iter().any(|event| {
        let Kind::Landed {
            commit: named,
            evidence,
            executor,
            ..
        } = &event.kind
        else {
            return false;
        };
        if named == commit {
            return true;
        }
        let work = event.subject.id();
        let judged = *evidence == Evidence::Gate && executor.is_some() && !event.bootstrap;
        let by_work = own.as_deref().filter(|_| judged);
        // Хэш события чужой работы покрывает лишь названный коммит, он проверен выше, и git не
        // зовётся. `self` разрешается по таблице внёсших его коммитов: это дёшево.
        if named != SELF_COMMIT && by_work != Some(work) {
            return false;
        }
        landings
            .landing_of(root, event)
            .is_some_and(|landing| work_range::covers(repo, &landing, work, commit, by_work))
    })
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
