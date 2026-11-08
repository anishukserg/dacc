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

use crate::access::admission::{self, Admission, Records};
use crate::code;
use crate::config::Config;
use crate::gate::journal_self::{introduced_self_landings, Key};
use crate::git::{self, Repo};
use crate::work::{short, usage, Refusal};
use crate::{loosening, work_range};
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

/// Права приземления: состояния записей допуска, в каждом из которых право должно держаться
/// (пересечение). Приземление без коммитов работы с выдачами читает одно состояние — родителя
/// приземления.
pub(crate) struct Rights(Vec<Records>);

impl Rights {
    /// Права одного состояния.
    pub(crate) fn single(records: Records) -> Rights {
        Rights(vec![records])
    }

    /// Допуск профиля `profile` по праву `name`: право есть, только если оно есть в каждом
    /// состоянии; первый отказ — итог.
    pub(crate) fn right(&self, profile: Option<String>, name: &'static str) -> Admission {
        let mut first = None;
        for records in &self.0 {
            let verdict = admission::right_for(profile.clone(), records.clone(), name);
            if !verdict.allowed {
                return verdict;
            }
            first.get_or_insert(verdict);
        }
        first.unwrap_or_else(|| admission::right_for(profile, Vec::new(), name))
    }
}

/// Права исполнителя `profile` при приземлении `landing` работы `work` (находки 7 и 8 ревью
/// v-grant-landed-by-work, ADR-2026-079). Приземление судит выдачи прав и перенос границы
/// собственных коммитов работы (`land_rights` требует loosen), поэтому права читаются без них:
///
/// - выдача или перенос границы коммита работы, который приземление покрывает, не отказывает
///   его как неприземлённый (`skip` в [`admission::rights_checked`]); выдачи чужих работ в том же
///   диапазоне отказывают, как всегда;
/// - они не служат правом исполнителю. Право считается, только если оно есть в обоих состояниях:
///   до коммитов работы (записи в родителе самого раннего из них) и в родителе приземления. Первое
///   исключает выдачу себе: профиль без loosen, выдавший себе loosen ранним коммитом работы,
///   приземлить её не может. Второе оставляет в силе каждое снятие права после начала работы,
///   в том числе пришедшее слиянием: снятое право ритуал не воскрешает. Выдачи других работ после
///   начала этой на приземление не действуют, пока оно не завершено: пересечение строгое.
///   Границу читают так же: коммит одобрен, только если он предок и границы до работы, и границы
///   родителя ([`admission::rights_checked`]), поэтому и ужесточение границы действует, а перенос
///   границы самой работы ничего не одобряет.
///
/// Нет коммитов работы с выдачами — ровно [`admission::rights_in_force_for`] в родителе
/// приземления.
pub(crate) fn rights_for_landing(
    repo: &Repo,
    landing: &str,
    work: &str,
    profile: Option<&str>,
) -> Result<Rights, Refusal> {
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
        return admission::rights_in_force_for(repo, &parent, profile).map(Rights::single);
    };
    let base = format!("{first}^");
    let now = admission::rights_checked(repo, &parent, Some(&base), profile, &own)?;
    Ok(Rights(vec![now, admission::tree_records(repo, &base)]))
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
    rights_for_landing(repo, landing, work, Some(executor))
        .is_ok_and(|rights| rights.right(Some(executor.to_owned()), "loosen").allowed)
}
