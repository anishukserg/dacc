//! Граница привязки ревью при пересмотре приземлений (ADR-2026-080, работа
//! w-review-binding-through). Настройка `review_binding_through` в `dacc.toml`
//! освобождает приземление, внесённое в журнал коммитом, который равен границе или
//! её предок, от привязки ревью к дереву: существования названного коммита, его
//! места в истории и равенства деревьев (`review-stale`, `review-not-durable`). Всё
//! остальное судится: право приземления, право и подпись ослабления, независимость
//! ревьюера, открытые находки.
//!
//! Что освобождается. Только приземление, чья запись внесена коммитом диапазона
//! (`step`), не младшим границы. Создаваемый коммит хука, `work land` и `work done`
//! границу не читают: их событие ещё не внесено, оно новее любой границы. Приземление
//! после границы судится, даже если называет коммит до неё.
//!
//! Какое дерево читается. Граница объявляется позже приземлений, которые она
//! покрывает, поэтому настройка берётся из дерева вершины пересмотра (`--at`, для
//! pre-push — отправляемая вершина), а не из дерева судимого коммита.
//!
//! Когда граница в силе. Только когда каждый коммит истории вершины, введший ключ или
//! перенёсший его вперёд (ручка ослабления), приземлён держателем права loosen: событие
//! landed называет этот коммит либо работу с трейлером `Dacc-Work`, чьи коммиты
//! (достижимые из родителя приземляемого) его содержат, а исполнитель события держит
//! loosen в правах, действующих в родителе приземляемого коммита. Судится каждый коммит
//! истории вершины, тронувший `dacc.toml`, слияния тоже ([`unlanded`]), и каждый называет
//! своим значением коммит истории своего родителя: потомок вершины прощал бы новые
//! приземления. Иначе граница не в силе: пересмотр отказывает, как без неё, и
//! называет причину. Так же, как у границы одобренных выдач, перенос границы
//! вперёд, которого никто с правом не приземлил, ничего не одобряет.

use super::journal_self::{introduced_self_landings, Key};
use super::Gate;
use crate::access::admission;
use crate::config::Config;
use crate::git::{self, Repo};
use crate::work::short;
use crate::{layout, loosening, work_range};
use dacc_journal::{Event, Evidence, Kind, SELF_COMMIT};
use std::cell::OnceCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Граница, объявленная настройкой вершины пересмотра.
pub(super) struct Boundary {
    /// Коммит границы, разрешённый в полный хэш; `None` — значение не разрешается.
    commit: Option<String>,
    /// Почему граница не в силе; `None` — в силе.
    flaw: Option<String>,
}

/// Граница вершины, вычисленная один раз за прогон: у видов калитки по коммитам
/// диапазона вершина одна, и общая ячейка не гонит ту же историю заново.
pub(super) type Cached = Rc<OnceCell<Option<Boundary>>>;

impl Boundary {
    /// Приземление, внесённое коммитом `step`, граница затрагивает: `step` не младше
    /// её (или значение границы не разрешилось: отказ называет и это).
    fn concerns(&self, repo: &Repo, step: &str) -> bool {
        self.commit.as_deref().is_none_or(|boundary| {
            git::succeeds(&repo.root, &["merge-base", "--is-ancestor", step, boundary])
        })
    }
}

impl Gate {
    /// Граница вершины пересмотра `self.at`; `None` — настройка её не объявляет.
    fn boundary(&self, repo: &Repo) -> Option<&Boundary> {
        self.through.get_or_init(|| judge(repo, &self.at)).as_ref()
    }

    /// Судить ли привязку ревью приземления, внесённого коммитом диапазона: отказ
    /// `refused` (код привязки) снимается границей в силе. `Ok(true)` — привязку не
    /// судить; `Err` — отказ с причиной, почему граница, которая его покрыла бы, не
    /// применена. Не диапазон (хук, команда) границу не читает.
    pub(super) fn bound_by_history(&self, repo: &Repo) -> Result<bool, String> {
        let (Some(step), Some(boundary)) = (self.step.as_deref(), self.boundary(repo)) else {
            return Ok(false);
        };
        if !boundary.concerns(repo, step) {
            return Ok(false);
        }
        match &boundary.flaw {
            None => Ok(true),
            Some(flaw) => Err(format!(
                "review_binding_through in dacc.toml does not apply: {flaw}"
            )),
        }
    }
}

/// Граница в настройке вершины `tip` и то, в силе ли она.
fn judge(repo: &Repo, tip: &str) -> Option<Boundary> {
    let root = repo.root.as_path();
    let config = match Config::read_tree(root, tip) {
        Ok(config) => config,
        Err(error) => {
            return Some(Boundary {
                commit: None,
                flaw: Some(format!("the settings at {tip} are not read: {error}")),
            })
        }
    };
    let value = config.review_binding_through.clone()?;
    let Some(commit) = loosening::resolve_cutoff(root, &value) else {
        return Some(Boundary {
            commit: None,
            flaw: Some(format!("{value} names no commit of this repository")),
        });
    };
    let flaw = unlanded(repo, tip, &config);
    Some(Boundary {
        commit: Some(commit),
        flaw,
    })
}

/// Причина, по которой граница не в силе: первый ослабляющий коммит истории вершины
/// без приземления держателем loosen или с границей не из истории. `None` — в силе.
///
/// Судится каждый коммит истории вершины, тронувший `dacc.toml`, слияния тоже
/// (`--full-history`), и без выбора по тексту строки: разбор настройки обрезает пробелы,
/// и ключ с отступом — ключ. Каждый коммит сравнивается со своим первым родителем
/// ([`loosening::review_through_knobs`]) и называет коммит до себя своим значением, а не
/// нынешней границей: второй перенос вперёд судится так же, как первый. Слияние,
/// чьё значение равно значению одного из родителей, ключ не вносит, а наследует: его ввёл
/// коммит истории, и тот судится сам.
fn unlanded(repo: &Repo, tip: &str, config: &Config) -> Option<String> {
    let root = repo.root.as_path();
    let log = git::read(
        root,
        &[
            "log",
            "--format=%H",
            "--full-history",
            "--reverse",
            tip,
            "--",
            layout::CONFIG,
        ],
    );
    let Some(log) = log else {
        return Some(format!("the history of {tip} cannot be read"));
    };
    let mut landings: Option<Landings> = None;
    for commit in log.lines() {
        if inherits_key(root, commit) || loosening::review_through_knobs(root, commit).is_empty() {
            continue;
        }
        if let Some(declared) = declared_by(root, commit) {
            if !before_declaration(root, commit, &declared) {
                return Some(format!(
                    "the boundary commit {} is not a commit of the history before commit {}, which declares it",
                    short(&declared),
                    short(commit)
                ));
            }
        }
        let landings = landings.get_or_insert_with(|| Landings::read(root, tip, config));
        if !landed_by_holder(repo, landings, commit) {
            return Some(format!(
                "commit {}, which introduced or moved it forward, is not landed by a profile holding the loosen right",
                short(commit)
            ));
        }
    }
    None
}

/// Значение ключа в настройке ревизии `rev`; `None` — ключа нет или настройку не разобрать.
fn key_at(root: &std::path::Path, rev: &str) -> Option<String> {
    Config::read_tree(root, rev).ok()?.review_binding_through
}

/// Слияние `commit` наследует значение ключа: оно равно значению одного из родителей.
fn inherits_key(root: &std::path::Path, commit: &str) -> bool {
    let line = git::read(root, &["rev-list", "--parents", "-n", "1", commit]).unwrap_or_default();
    let parents: Vec<&str> = line.split_whitespace().skip(1).collect();
    let Some(value) = key_at(root, commit).filter(|_| parents.len() > 1) else {
        return false;
    };
    parents
        .iter()
        .any(|parent| key_at(root, parent).as_deref() == Some(value.as_str()))
}

/// Коммит границы, который `commit` объявляет своей настройкой; `None` — значение не
/// разрешается (граница, ничего не названная, ничего не прощала).
fn declared_by(root: &std::path::Path, commit: &str) -> Option<String> {
    loosening::resolve_cutoff(root, &key_at(root, commit)?)
}

/// Граница — коммит, равный родителю ослабляющего коммита `commit` или его предок.
fn before_declaration(root: &std::path::Path, commit: &str, boundary: &str) -> bool {
    let parent = format!("{commit}^");
    git::succeeds(root, &["merge-base", "--is-ancestor", boundary, &parent])
}

/// События журнала вершины и приземления `self`, найденные один раз за прогон.
struct Landings {
    events: Vec<Event>,
    introduced: HashMap<Key, String>,
}

impl Landings {
    fn read(root: &std::path::Path, tip: &str, config: &Config) -> Landings {
        Landings {
            events: loosening::journal_events(root, tip, config),
            introduced: introduced_self_landings(root, tip, config),
        }
    }
}

/// Коммит приземлён держателем loosen: событие landed (с доказательством калитки)
/// называет его либо работу с его трейлером, чьи коммиты его содержат, а исполнитель
/// события держит loosen в правах родителя приземляемого коммита.
fn landed_by_holder(repo: &Repo, landings: &Landings, commit: &str) -> bool {
    let root = repo.root.as_path();
    let own = trailer_work(root, commit);
    landings.events.iter().any(|event| {
        let Kind::Landed {
            commit: named,
            tree,
            evidence: Evidence::Gate,
            executor: Some(executor),
            ..
        } = &event.kind
        else {
            return false;
        };
        let work = event.subject.id();
        let landing = if named == SELF_COMMIT {
            landings
                .introduced
                .get(&(work.to_owned(), tree.clone()))
                .cloned()
        } else {
            git::read(
                root,
                &[
                    "rev-parse",
                    "--verify",
                    "-q",
                    &format!("{named}^{{commit}}"),
                ],
            )
        };
        let Some(landing) = landing else {
            return false;
        };
        let covers = landing == commit
            || (own.as_deref() == Some(work)
                && work_range::commits(repo, &landing, work)
                    .iter()
                    .any(|earlier| earlier == commit));
        covers && holds_loosen(repo, &landing, executor)
    })
}

/// Исполнитель держит loosen в правах, действующих в родителе приземляемого коммита.
fn holds_loosen(repo: &Repo, landing: &str, executor: &str) -> bool {
    let parent = format!("{landing}^");
    admission::rights_in_force_for(repo, &parent, Some(executor)).is_ok_and(|records| {
        admission::right_for(Some(executor.to_owned()), records, "loosen").allowed
    })
}

/// Работа коммита по его трейлеру `Dacc-Work`.
fn trailer_work(root: &std::path::Path, commit: &str) -> Option<String> {
    let body = git::read(root, &["log", "-1", "--format=%B", commit])?;
    body.lines().find_map(|line| {
        line.strip_prefix("Dacc-Work:")
            .map(|work| work.trim().to_owned())
            .filter(|work| !work.is_empty())
    })
}
