//! Исполнитель в новых событиях журнала (работа w-landing-executor, тезис 4
//! DACC.md): события gate и landed называют профиль, чьи права проверил
//! `work land` или `work done`; started называет автора работы
//! (w-land-independence), но необязательно: профиль не объявлен у захвата
//! прежнего инструмента, а названный обязан иметь запись допуска. Калитка не знает, какой профиль объявил
//! автор коммита, и права за него не пересчитывает; она проверяет то, что
//! видит дерево: исполнитель нового события — запись допуска (`admission/`) в
//! дереве опоры, то есть до коммита. Выдуманное имя журнал не принимает.
//! Права профиля на приземление решает запись допуска при самом приземлении.
//!
//! Новое событие — запись `journal.toml` с номером, которого в опоре нет.
//! Прежние события исполнителя не несут и не проверяются; новое приземление,
//! восстановленное из истории (`evidence = "history"`), его не несёт тоже.

use super::Gate;
use crate::git;
use dacc_journal::{Event, Evidence, Kind};
use std::collections::BTreeSet;
use std::fs;

impl Gate {
    /// Проблемы исполнителя среди новых событий gate и landed проверяемого дерева.
    pub(super) fn executor_problems(&self, events: &[Event]) -> Vec<String> {
        let known = self.base_entries();
        let fresh: Vec<&Event> = events
            .iter()
            .filter(|event| entry_number(event).is_some_and(|number| number >= known))
            .collect();
        if fresh.iter().all(|event| !names_executor(&event.kind)) {
            return Vec::new();
        }
        let profiles = self.admission_profiles();
        // Начальное приземление читает права из дерева самого коммита
        // (w-admission-bootstrap): до коммита записей может не быть совсем.
        let own = if fresh.iter().any(|event| event.bootstrap) {
            self.own_profiles()
        } else {
            BTreeSet::new()
        };
        let mut problems = Vec::new();
        for event in fresh {
            let executor = match executor_of(&event.kind) {
                Executor::NotCarried => continue,
                Executor::Unnamed => None,
                Executor::Named(name) => Some(name),
            };
            let (known, whose) = if event.bootstrap {
                (&own, "the tree of the bootstrap commit")
            } else {
                (&profiles, "the tree before the commit")
            };
            match executor {
                Some(name) if known.contains(name) => {}
                Some(name) => problems.push(format!(
                    "{}: the executor {name} has no admission record in {whose}",
                    event.file
                )),
                None if exempt(&event.kind) => {}
                None => problems.push(format!(
                    "{}: a new {} event names no executor",
                    event.file,
                    event.kind.name()
                )),
            }
        }
        problems
    }

    /// Число записей `journal.toml` в опоре; нет опоры или файла — ноль.
    pub(super) fn base_entries(&self) -> usize {
        let journal = self.config.journal_file();
        git::read(&self.root, &["show", &format!("{}:{journal}", self.base)])
            .and_then(|text| dacc_journal::format::parse_events(&text).ok())
            .map_or(0, |records| records.len())
    }

    /// Профили записей допуска до коммита: дерево опоры, а без опоры (первый
    /// коммит) — проверяемое дерево, раньше которого ничего нет.
    fn admission_profiles(&self) -> BTreeSet<String> {
        let dir = format!("{}/admission/", self.config.doc);
        let object = format!("{}^{{commit}}", self.base);
        if !git::succeeds(&self.root, &["rev-parse", "--verify", "-q", &object]) {
            return self.own_profiles();
        }
        let listing = git::read(
            &self.root,
            &["ls-tree", "--name-only", &self.base, "--", &dir],
        )
        .unwrap_or_default();
        slugs(
            listing
                .lines()
                .filter_map(|path| path.strip_prefix(&dir))
                .map(str::to_owned),
        )
    }

    /// Профили записей допуска проверяемого дерева.
    fn own_profiles(&self) -> BTreeSet<String> {
        let dir = format!("{}/admission/", self.config.doc);
        let names = fs::read_dir(self.tree.join(dir))
            .map(|entries| {
                entries
                    .flatten()
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        slugs(names)
    }
}

/// Профили по именам файлов записей `<profile>.rs`.
fn slugs(names: impl IntoIterator<Item = String>) -> BTreeSet<String> {
    names
        .into_iter()
        .filter_map(|name| name.strip_suffix(".rs").map(str::to_owned))
        .collect()
}

/// Номер записи `journal.toml#N`; у файла прежнего формата номера нет.
pub(super) fn entry_number(event: &Event) -> Option<usize> {
    event.file.strip_prefix("journal.toml#")?.parse().ok()
}

/// Вид события несёт исполнителя: started, gate и landed.
fn names_executor(kind: &Kind) -> bool {
    matches!(
        kind,
        Kind::Started { .. } | Kind::Gate { .. } | Kind::Landed { .. }
    )
}

/// Что событие говорит об исполнителе.
#[derive(Debug, PartialEq, Eq)]
enum Executor<'a> {
    /// Вид события исполнителя не несёт.
    NotCarried,
    /// Несёт, но не назван.
    Unnamed,
    /// Несёт и называет профиль.
    Named(&'a str),
}

/// Исполнитель события: `NotCarried` — вид исполнителя не несёт, `Unnamed` —
/// несёт, но не назван.
fn executor_of(kind: &Kind) -> Executor<'_> {
    match kind {
        Kind::Started { executor }
        | Kind::Gate { executor, .. }
        | Kind::Landed { executor, .. } => executor
            .as_deref()
            .map_or(Executor::Unnamed, Executor::Named),
        Kind::Abandoned { .. } | Kind::Closed | Kind::Void { .. } => Executor::NotCarried,
    }
}

/// Исполнителя вправе не называть захват (автор неизвестен, и проверка
/// независимости это скажет) и приземление из истории: прошлое восстановлено.
fn exempt(kind: &Kind) -> bool {
    matches!(
        kind,
        Kind::Started { .. }
            | Kind::Landed {
                evidence: Evidence::History,
                ..
            }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use dacc_journal::{GateVerdict, Subject};

    fn landed(executor: Option<&str>, evidence: Evidence) -> Kind {
        Kind::Landed {
            commit: "a".repeat(40),
            tree: "a".repeat(40),
            evidence,
            proofs: Vec::new(),
            executor: executor.map(str::to_owned),
        }
    }

    #[test]
    fn only_started_gate_and_landed_carry_an_executor() {
        let gate = Kind::Gate {
            gate: "commit".into(),
            tree: "a".repeat(40),
            verdict: GateVerdict::Prose("ok".into()),
            executor: Some("a-x".into()),
        };
        assert_eq!(executor_of(&gate), Executor::Named("a-x"));
        assert_eq!(executor_of(&Kind::Closed), Executor::NotCarried);
        let started = Kind::Started {
            executor: Some("a-x".into()),
        };
        assert_eq!(executor_of(&started), Executor::Named("a-x"));
        assert!(exempt(&Kind::Started { executor: None }));
        assert_eq!(
            executor_of(&landed(None, Evidence::Gate)),
            Executor::Unnamed,
            "a landing without a name is a problem for the gate"
        );
        assert!(exempt(&landed(None, Evidence::History)));
        assert!(!exempt(&landed(None, Evidence::Gate)));
    }

    #[test]
    fn entries_are_numbered_by_position() {
        let at = "2026-09-11T03:15:00Z".to_owned();
        let mut event = Event::new(
            Subject::Work("w-1".to_owned()),
            at,
            Kind::Started { executor: None },
        );
        assert_eq!(entry_number(&event), None);
        event.file = "journal.toml#12".to_owned();
        assert_eq!(entry_number(&event), Some(12));
    }
}
