//! Пометка начального приземления в новых событиях журнала (работа
//! w-admission-bootstrap, `access::bootstrap`): событие gate или landed с
//! `bootstrap = "true"` законно только у приземления коммита, который вводит
//! ключ `admission_approved_through`, при том что ни в одном коммите его
//! истории ключа не было. Калитка проверяет это по истории и дереву, а не
//! верит пометке: выдуманная пометка обошла бы проверку неприземлённых выдач
//! при чтении прав. Пометка на gate законна, если в журнале есть пометка на
//! landed той же работы и того же дерева.
//!
//! Новое событие — запись `journal.toml` с номером, которого в опоре нет;
//! события прежнего каталога без номера проверяются все.

use super::journal_executor::entry_number;
use super::Gate;
use crate::access::bootstrap;
use crate::config::Config;
use crate::git;
use dacc_journal::{Event, Kind, SELF_COMMIT};

impl Gate {
    /// Проблемы пометки `bootstrap` среди новых событий проверяемого дерева.
    pub(super) fn bootstrap_problems(&self, events: &[Event]) -> Vec<String> {
        let known = self.base_entries();
        let marked: Vec<&Event> = events
            .iter()
            .filter(|event| event.bootstrap)
            .filter(|event| entry_number(event).is_none_or(|number| number >= known))
            .collect();
        let mut problems = Vec::new();
        for event in marked {
            match &event.kind {
                Kind::Landed { commit, .. } => {
                    if let Some(reason) = self.unjustified(commit) {
                        problems.push(format!("{}: {reason}", event.file));
                    }
                }
                Kind::Gate { tree, .. } => {
                    let landed = events.iter().any(|other| {
                        other.bootstrap
                            && other.subject == event.subject
                            && matches!(&other.kind, Kind::Landed { tree: landed, .. } if landed == tree)
                    });
                    if !landed {
                        problems.push(format!(
                            "{}: a bootstrap gate event without a bootstrap landing of the same work and tree",
                            event.file
                        ));
                    }
                }
                Kind::Started { .. }
                | Kind::Abandoned { .. }
                | Kind::Closed
                | Kind::Void { .. } => {}
            }
        }
        problems
    }

    /// Почему приземление коммита `commit` не начальное; `None` — законное.
    /// `self` — коммит, который создаётся: его дерево — проверяемое, родитель —
    /// опора.
    fn unjustified(&self, commit: &str) -> Option<String> {
        let (parent, introduces) = if commit == SELF_COMMIT {
            (
                self.base.clone(),
                self.config.admission_approved_through.is_some(),
            )
        } else {
            let introduces = Config::read_tree(&self.root, commit)
                .is_ok_and(|config| config.admission_approved_through.is_some());
            (format!("{commit}^"), introduces)
        };
        let exists = format!("{parent}^{{commit}}");
        if !git::succeeds(&self.root, &["rev-parse", "--verify", "-q", &exists]) {
            return Some(format!(
                "a bootstrap landing of {commit} has no parent commit to check the history of"
            ));
        }
        if !introduces {
            return Some(format!(
                "a bootstrap landing of {commit}: the commit does not set admission_approved_through"
            ));
        }
        match bootstrap::open(&self.root, &parent) {
            Ok(true) => None,
            Ok(false) => Some(format!(
                "a bootstrap landing of {commit}: admission_approved_through was already in the history before it"
            )),
            Err(error) => Some(format!("a bootstrap landing of {commit}: {error}")),
        }
    }
}
