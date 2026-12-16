//! Восстановление из истории в новых событиях журнала (работа
//! w-history-evidence, заявка i-history-evidence, четвёртая находка
//! v-gate-landing-recheck).
//!
//! Приземление с `evidence = "history"` восстанавливает работу, сделанную до
//! журнала: у неё нет ни события gate, ни права приземления, ни проверки по
//! радиусу, и перепроверка команды (`journal_landing`) такое событие не судит.
//! Законный источник такого события один — `cargo dacc journal import`. Событие
//! с той же пометкой, дописанное руками для работы, сделанной при журнале,
//! обошло бы всё: ни прав, ни независимости, ни доказательства. Поэтому новое
//! событие `landed` с `evidence = "history"` калитка принимает, только если оно
//! записано так, как пишет импорт, иначе отказывает кодом
//! `history-evidence-invalid`, называя запись журнала и причину.
//!
//! Что проверяется для каждого нового события:
//!
//! - коммит записи — коммит одного журнала: он не слияние и меняет только
//!   `journal.toml`, прежний каталог журнала и порождённые пути проекта
//!   (`derived_paths` опоры: то, что проект объявил порождаемым, команда коммита
//!   включает в коммит сама). Импорт коммитит ровно это. Слияние приносит
//!   приземления ветки, которые судили там, где их написали, и своих не пишет;
//! - у работы нет других событий в журнале (в том числе отменённых): импорт
//!   восстанавливает только работу в стадии «событий нет», свёртка принимает
//!   историю только у неё же. Начатая работа с коммитом новее `started` отвергается
//!   здесь же, не доходя до сборки крейта документов;
//! - названный коммит существует и лежит в истории опоры, то есть строго раньше
//!   коммита записи; `commit = "self"` разбор журнала отвергает сам;
//! - названный коммит не принадлежит другой работе: трейлеров работы у него нет
//!   (история до трейлеров, `--land <work>=<commit>`) или среди них трейлер этой
//!   работы (`Dacc-Work`, прежний `Slipway-Work`);
//! - названный коммит и каждый коммит с трейлером этой работы в истории старше
//!   журнала: лежат в истории строго раньше первого коммита, где в журнале есть
//!   события. Работа, часть которой сделана при журнале, не «приземлена до
//!   него». Её ведут командами: `work next`, `work land` (в том числе
//!   `--commit` для уже сделанного коммита) или `work done`. Возраст берётся из
//!   графа истории, а не из дат коммитов: дату коммита пишет автор коммита.
//!
//! Без обратной силы: диапазон не судит коммит, чей Cargo.lock закрепляет
//! dacc-work ниже `version::JOURNAL_RANGE_SINCE` (`journal_range`), а прежние
//! события, уже лежащие в опоре, не судятся, как и везде в журнале. Хук
//! pre-commit судит создаваемый коммит всегда.
//!
//! Слияние в процессе (pre-commit с `MERGE_HEAD`): событие, которое уже есть в
//! журнале приносимой вершины, приносится слиянием и не судится; написанное в
//! самом слиянии отвергается. В диапазоне то же решает `journal_range`.
//!
//! Граница — в документации `journal_landing`: подтверждение человека калитка
//! не аттестует.

use super::journal_range::same_event;
use super::Gate;
use crate::config::Config;
use crate::work::short;
use crate::{git, loosening};
use dacc_journal::{Event, Evidence, Kind};
use std::path::Path;

/// Сколько файлов называть в тексте отказа.
const NAMED: usize = 3;

/// Отказ слияния, написавшего приземление из истории.
const MERGE: &str = "written by a merge commit: a merge brings the landings of its branch, judged where they were written, and writes none of its own";

/// Что известно о прошлом опоры, пока судится хотя бы одно событие.
struct Past {
    /// Первый коммит истории, где в журнале есть события; `None` — журнал в
    /// истории не начинался.
    began: Option<String>,
    /// Коммиты истории с трейлерами работ: хэш и номера работ.
    trailers: Vec<(String, Vec<String>)>,
}

impl Gate {
    /// Отказы новых приземлений из истории среди `events`, которые выбирает
    /// `keep`; пусто — все записаны так, как пишет импорт.
    pub(super) fn history_problems(
        &self,
        events: &[Event],
        keep: impl Fn(&Event) -> bool,
    ) -> Vec<String> {
        let mut fresh = self.fresh_landings(events, Evidence::History, keep);
        if fresh.is_empty() {
            return Vec::new();
        }
        let merging = self.is_merging();
        if merging && self.step.is_none() {
            let theirs = loosening::journal_events(&self.root, "MERGE_HEAD", &self.config);
            fresh.retain(|event| !theirs.iter().any(|old| same_event(old, event)));
        }
        let shape = self.import_shape(merging);
        let past = shape.is_none().then(|| self.past());
        fresh
            .into_iter()
            .filter_map(|event| {
                let why = match (&shape, &past) {
                    (Some(why), _) => Some(why.clone()),
                    (None, Some(past)) => self.refusal(events, event, past),
                    (None, None) => None,
                };
                why.map(|why| format!("{}: {why}", event.file))
            })
            .collect()
    }

    /// Отказ одного события: порядок — от дешёвого к дорогому.
    fn refusal(&self, events: &[Event], event: &Event, past: &Past) -> Option<String> {
        let Kind::Landed { commit, .. } = &event.kind else {
            return None;
        };
        let id = event.subject.id();
        if let Some(other) = events
            .iter()
            .find(|other| other.subject == event.subject && other.file != event.file)
        {
            return Some(format!(
                "work {id} has other events in the journal ({}): only a work with no events is restored from history",
                other.file
            ));
        }
        let Some(full) = self.resolve(commit) else {
            return Some(format!("commit {commit} is not in the repository"));
        };
        if !git::succeeds(
            &self.root,
            &["merge-base", "--is-ancestor", &full, &self.base],
        ) {
            return Some(format!(
                "commit {} is not in the history before this commit",
                short(&full)
            ));
        }
        let named = past.trailers.iter().find(|(sha, _)| *sha == full);
        if let Some((_, works)) = named.filter(|(_, works)| !works.iter().any(|work| work == id)) {
            return Some(format!(
                "commit {} is based on work {}, not on {id}",
                short(&full),
                works.join(", ")
            ));
        }
        let own = past
            .trailers
            .iter()
            .filter(|(_, works)| works.iter().any(|work| work == id))
            .map(|(sha, _)| sha.as_str());
        // Все коммиты работы старше журнала — отказа нет.
        let late = std::iter::once(full.as_str())
            .chain(own)
            .find(|sha| !self.predates(past, sha))?;
        let began = past.began.as_deref().map_or("", short);
        Some(if late == full {
            format!(
                "commit {} does not predate the journal: the journal began at {began} and the commit is not in the history before it",
                short(&full)
            )
        } else {
            format!(
                "work {id} has a commit {} that does not predate the journal: the journal began at {began}, and a work done after it is landed by cargo dacc work land or work done",
                short(late)
            )
        })
    }

    /// Коммит старше журнала: журнал в истории не начинался, или коммит лежит
    /// строго раньше первого коммита с событиями.
    fn predates(&self, past: &Past, commit: &str) -> bool {
        past.began.as_deref().is_none_or(|began| {
            commit != began
                && git::succeeds(&self.root, &["merge-base", "--is-ancestor", commit, began])
        })
    }

    /// Полный хэш коммита, названного в событии; `None` — это не коммит. Только
    /// шестнадцатеричная запись: слово из журнала не должно стать флагом git.
    fn resolve(&self, commit: &str) -> Option<String> {
        let hex = (4..=64).contains(&commit.len()) && commit.bytes().all(|b| b.is_ascii_hexdigit());
        if !hex {
            return None;
        }
        git::read(
            &self.root,
            &[
                "rev-parse",
                "--verify",
                "-q",
                &format!("{commit}^{{commit}}"),
            ],
        )
    }

    /// Идёт слияние: коммит диапазона — слияние, а для создаваемого коммита в
    /// каталоге git лежит `MERGE_HEAD`.
    fn is_merging(&self) -> bool {
        match &self.step {
            Some(step) => self.parents_of(step).len() > 1,
            None => git::succeeds(&self.root, &["rev-parse", "-q", "--verify", "MERGE_HEAD"]),
        }
    }

    /// Почему коммит не коммит одного журнала; `None` — он таков или сравнивать
    /// не с чем (у корня опоры нет, и приземлять из истории нечего: отказывает
    /// сверка с историей).
    fn import_shape(&self, merging: bool) -> Option<String> {
        if merging {
            return Some(MERGE.to_owned());
        }
        let parent = self.base_commit()?;
        let commit = match &self.step {
            Some(step) => step.clone(),
            None => match self.made_commit() {
                Ok(commit) => commit,
                Err(why) => return Some(why),
            },
        };
        let Some(changed) = git::read(
            &self.root,
            &[
                "diff-tree",
                "-r",
                "--no-renames",
                "--name-only",
                "-z",
                &parent,
                &commit,
            ],
        ) else {
            return Some("the files changed by the commit cannot be read".to_owned());
        };
        // Порождённые пути проекта берутся из опоры: коммит не расширит их сам.
        let derived = Config::read_tree(&self.root, &parent)
            .map(|config| config.derived_paths)
            .unwrap_or_default();
        let file = self.config.journal_file();
        let under = |path: &str, dir: &str| {
            path.strip_prefix(dir)
                .is_some_and(|rest| rest.starts_with('/'))
        };
        let others: Vec<&str> = changed
            .split('\0')
            .filter(|path| {
                !path.is_empty()
                    && *path != file
                    && !under(path, &self.config.journal_dir())
                    && !derived
                        .iter()
                        .any(|derived| path == derived || under(path, derived))
            })
            .collect();
        if others.is_empty() {
            return None;
        }
        let more = others.len().saturating_sub(NAMED);
        let mut named = others[..others.len() - more].join(", ");
        if more > 0 {
            named.push_str(&format!(" and {more} more"));
        }
        Some(format!(
            "the commit also changes {named}: a restoration from history is written alone, by cargo dacc journal import"
        ))
    }

    /// Прошлое опоры: начало журнала и коммиты с трейлерами работ.
    fn past(&self) -> Past {
        Past {
            began: self.journal_began_at(),
            trailers: self.work_trailers(),
        }
    }

    /// Первый коммит истории опоры, где в журнале есть события. Коммиты,
    /// тронувшие журнал, идут от старого к новому без упрощения истории по
    /// путям; запись README каталога журнала событий не даёт.
    fn journal_began_at(&self) -> Option<String> {
        let (file, dir) = (self.config.journal_file(), self.config.journal_dir());
        let touched = git::read(
            &self.root,
            &[
                "rev-list",
                "--reverse",
                "--topo-order",
                "--full-history",
                &self.base,
                "--",
                &file,
                &dir,
            ],
        )?;
        touched
            .lines()
            .find(|commit| self.holds_events(commit, &file, &dir))
            .map(str::to_owned)
    }

    /// В дереве коммита есть события: записи `journal.toml` или файлы прежнего
    /// каталога.
    fn holds_events(&self, commit: &str, file: &str, dir: &str) -> bool {
        let entries = git::read(&self.root, &["show", &format!("{commit}:{file}")])
            .is_some_and(|text| text.contains("[[events]]"));
        entries
            || git::read(
                &self.root,
                &["ls-tree", "-r", "--name-only", commit, "--", dir],
            )
            .is_some_and(|listing| {
                listing
                    .lines()
                    .any(|path| Path::new(path).extension().is_some_and(|ext| ext == "toml"))
            })
    }

    /// Коммиты истории опоры с трейлерами `Dacc-Work` и прежним `Slipway-Work`
    /// (до переименования, решение 29): те же два ключа читает импорт.
    fn work_trailers(&self) -> Vec<(String, Vec<String>)> {
        let log = git::read(
            &self.root,
            &[
                "log",
                "--format=%H %(trailers:key=Dacc-Work,valueonly,separator=%x20) %(trailers:key=Slipway-Work,valueonly,separator=%x20)",
                &self.base,
            ],
        )
        .unwrap_or_default();
        log.lines()
            .filter_map(|line| {
                let mut fields = line.split_whitespace();
                let commit = fields.next()?.to_owned();
                let works: Vec<String> = fields.map(str::to_owned).collect();
                (!works.is_empty()).then_some((commit, works))
            })
            .collect()
    }
}
