//! Приземления в журнале и коммиты, которые они покрывают (ADR-2026-079, работа
//! w-grant-landed-by-work). Событие landed называет приземлённый коммит хэшем, а
//! приземление `work done` без путей — словом `self`: коммит, внёсший само событие,
//! находится по истории журнала ([`introduced_self_landings`]). Такой коммит несёт один
//! журнал, а содержимое работы лежит в её более ранних коммитах ([`crate::work_range`]).
//!
//! Проверка, которая спрашивает «приземлён ли коммит», читает журнал этим модулем и
//! знает обе формы события: калитка границы привязки ревью (`gate::journal_through`) и
//! одобрение выдач прав (`loosening::unlanded_grant`). Сверка поля `commit` события с
//! хэшем видела бы только приземление с путями.

use crate::config::Config;
use crate::gate::journal_self::{introduced_self_landings, Key};
use crate::{git, loosening};
use dacc_journal::{Event, Kind, SELF_COMMIT};
use std::collections::HashMap;
use std::path::Path;

/// События журнала ревизии и приземления `self`, найденные один раз за прогон.
pub(crate) struct Landings {
    events: Vec<Event>,
    introduced: HashMap<Key, String>,
}

impl Landings {
    /// Журнал в дереве вершины `tip` и приземления `self` её истории.
    pub(crate) fn read(root: &Path, tip: &str, config: &Config) -> Landings {
        Landings {
            events: loosening::journal_events(root, tip, config),
            introduced: introduced_self_landings(root, tip, config),
        }
    }

    pub(crate) fn events(&self) -> &[Event] {
        &self.events
    }

    /// Коммит приземления события landed: названный хэш, разрешённый в коммит, а у
    /// приземления `self` — коммит, внёсший событие в журнал. `None` — событие не
    /// приземление или коммита нет (хэш не разрешается, событие `self` в истории не найдено).
    pub(crate) fn landing_of(&self, root: &Path, event: &Event) -> Option<String> {
        let Kind::Landed { commit, tree, .. } = &event.kind else {
            return None;
        };
        if commit == SELF_COMMIT {
            return self
                .introduced
                .get(&(event.subject.id().to_owned(), tree.clone()))
                .cloned();
        }
        git::read(
            root,
            &[
                "rev-parse",
                "--verify",
                "-q",
                &format!("{commit}^{{commit}}"),
            ],
        )
    }
}
