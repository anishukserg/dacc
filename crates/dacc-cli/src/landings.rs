//! Приземления в журнале и коммиты, которые они покрывают (ADR-2026-079, работа
//! w-grant-landed-by-work). Событие landed называет приземлённый коммит хэшем, а
//! приземление `work done` без путей — словом `self`: коммит, внёсший само событие,
//! находится по истории журнала ([`introduced_self_landings`]). Такой коммит несёт один
//! журнал, а содержимое работы лежит в её более ранних коммитах ([`crate::work_range`]);
//! приземление `work land` называет хэшем коммит, а ранние коммиты работы лежат до него так же.
//!
//! Проверка, которая спрашивает «приземлён ли коммит», читает журнал этим модулем и
//! знает обе формы события: калитка границы привязки ревью (`gate::journal_through`) и
//! одобрение выдач прав (`loosening::unlanded_grant`). Сверка поля `commit` события с
//! хэшем видела бы только приземлённый коммит, а не работу.

use crate::access::admission::{self, Records};
use crate::code;
use crate::config::Config;
use crate::gate::journal_self::{introduced_self_landings, Key};
use crate::git::{self, Repo};
use crate::work::{short, usage, Refusal};
use crate::{layout, loosening, work_range};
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

/// Исполнитель приземления `landing` держал loosen в правах, действующих в его родителе. Так
/// узнают, что приземление судило коммиты работы с выдачами прав: приземление 1.1 требует
/// loosen для ослабления в любом коммите работы (`land_rights`), а по форме события
/// приземление 1.0 неотличимо от него. Нет прав родителя — не держал.
pub(crate) fn holds_loosen(repo: &Repo, landing: &str, executor: &str) -> bool {
    let parent = format!("{landing}^");
    admission::rights_in_force_for(repo, &parent, Some(executor)).is_ok_and(|records| {
        admission::right_for(Some(executor.to_owned()), records, "loosen").allowed
    })
}

/// Права исполнителя `profile` при приземлении `landing` работы `work` (находка 7 ревью
/// v-grant-landed-by-work, ADR-2026-079). Приземление судит выдачи прав и перенос границы
/// собственных коммитов работы (`land_rights` требует loosen), поэтому права читаются без них:
///
/// - выдача или перенос границы коммита работы, который приземление покрывает, не отказывает
///   его как неприземлённый (`skip` в [`admission::rights_checked`]); выдачи чужих работ в том же
///   диапазоне отказывают, как всегда;
/// - они не служат правом исполнителю: записи допуска, которых коснулись эти коммиты, читаются в
///   состоянии до первого из них (родитель самого раннего), граница, если её касались, — тоже.
///   Профиль без loosen, выдавший себе loosen ранним коммитом работы, приземлить её не может.
///
/// Остальные записи и граница читаются в родителе приземления, как прежде: права, которые
/// выдали или сняли другие работы после начала этой, действуют. Нет коммитов работы с выдачами —
/// ровно [`admission::rights_in_force_for`] в родителе приземления.
pub(crate) fn rights_for_landing(
    repo: &Repo,
    landing: &str,
    work: &str,
    profile: Option<&str>,
) -> Result<Records, Refusal> {
    let parent = format!("{landing}^");
    let earlier = work_range::commits(repo, landing, work);
    let own = loosening::grant_commits(repo, &earlier).map_err(|error| {
        usage(
            code::TREE_NOT_READ,
            format!(
                "the grants of work {work} before commit {} cannot be read: {error}",
                short(landing)
            ),
        )
    })?;
    // Список идёт от новых к старым: самый ранний коммит с выдачей последний.
    let Some(first) = own.last() else {
        return admission::rights_in_force_for(repo, &parent, profile);
    };
    let base = format!("{first}^");
    let touched = |commit: &String| work_range::changes(repo, commit);
    let settings = own.iter().any(|commit| {
        touched(commit)
            .iter()
            .any(|(_, path)| path == layout::CONFIG)
    });
    let cutoff_at = if settings { &base } else { &parent };
    let mut records = admission::rights_checked(repo, &parent, cutoff_at, profile, &own)?;
    let dir = format!("{}/admission/", repo.config.doc);
    for commit in &own {
        for (_, path) in touched(commit) {
            let Some(slug) = path
                .strip_prefix(&dir)
                .and_then(|file| file.strip_suffix(".rs"))
                .filter(|slug| !slug.contains('/'))
            else {
                continue;
            };
            records.retain(|(known, _)| known != slug);
            if let Some(text) = git::read(&repo.root, &["show", &format!("{base}:{path}")]) {
                records.push((slug.to_owned(), text));
            }
        }
    }
    records.sort();
    Ok(records)
}

/// Исполнитель приземления `landing` работы `work` держал loosen в правах приземления
/// ([`rights_for_landing`]). Так грант-покрытие узнаёт, что приземление судило коммиты работы с
/// выдачами. `gate::journal_through` читает права родителя проще ([`holds_loosen`]) и этого не
/// меняет.
pub(crate) fn held_loosen_at_landing(
    repo: &Repo,
    landing: &str,
    work: &str,
    executor: &str,
) -> bool {
    rights_for_landing(repo, landing, work, Some(executor)).is_ok_and(|records| {
        admission::right_for(Some(executor.to_owned()), records, "loosen").allowed
    })
}
