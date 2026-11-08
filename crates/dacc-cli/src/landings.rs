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
use crate::work::{refused, short, usage, Refusal};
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

/// Права приземления работы: записи допуска родителя приземления и права, которые не считаются,
/// потому что их выдали коммиты самой работы. Приземление без таких коммитов читает одни записи.
pub(crate) struct Rights {
    records: Records,
    /// Профиль, право и коммит работы, который выдал право: право не в счёт.
    withheld: Vec<(String, String, String)>,
    work: String,
}

impl Rights {
    /// Права одного состояния, без вычитаний.
    pub(crate) fn single(records: Records) -> Rights {
        Rights {
            records,
            withheld: Vec::new(),
            work: String::new(),
        }
    }

    /// Допуск профиля `profile` по праву `name`: право записи, кроме права, которое выдал коммит
    /// самой работы.
    pub(crate) fn right(&self, profile: Option<String>, name: &'static str) -> Admission {
        let verdict = admission::right_for(profile.clone(), self.records.clone(), name);
        let grant = self
            .withheld
            .iter()
            .find(|(who, right, _)| Some(who) == profile.as_ref() && right == name);
        match grant {
            Some((_, _, commit)) if verdict.allowed => Admission {
                allowed: false,
                reason: format!(
                    "the profile does not hold the {name} right: it is granted by commit {} of work {}, and a grant of a work does not count for its own landing; the work itself granted this pair (profile, right), so a later grant of the same pair by another work does not restore it for this landing; the way out is a profile that holds the loosen right landing the work, or the work dropping its own grant of this pair (the commit that grants it leaves the history of the work); whatever right is withheld, only a profile with loosen lands a work whose commit grants a right",
                    short(commit),
                    self.work
                ),
                ..verdict
            },
            _ => verdict,
        }
    }
}

/// Права исполнителя `profile` при приземлении `landing` работы `work` (находки 7–11 ревью
/// v-grant-landed-by-work, ADR-2026-079). Принцип: права и граница читаются так, как если бы
/// коммитов работы не было в истории. Приземление судит выдачи и перенос границы собственных
/// коммитов работы (`land_rights` требует loosen), и они не служат ему правом; что сделали
/// другие работы, остаётся: их приземлённые выдачи, снятия, ужесточения и переносы границы.
///
/// - Записи допуска и неприземлённые выдачи читаются в родителе приземления
///   ([`admission::rights_checked`]), а коммиты работы с выдачами пропущены как неприземлённые:
///   выдача чужой работы в том же диапазоне отказывает, как всегда.
/// - Из прав вычтена каждая пара (профиль, право), которую выдал любой коммит работы
///   ([`loosening::work_grants`]): выдача себе, повторная выдача после снятия и любое чередование
///   не дают права. Вычитание не знает порядка коммитов и веток. Это второй случай, где модель
///   строже мира без работы (после границы, находка 13): право, которое после выдачи работы
///   сняла и выдала заново другая приземлённая работа, для этого приземления остаётся вычтенным;
///   отказ говорит это и называет выход — приземление работы держателем loosen, какое бы право ни
///   было вычтено (находка 19), или работа без своей выдачи этой пары (находка 18).
/// - Граница: если ни один коммит работы её не переносил, читается значение родителя, как его
///   поставили другие работы. Если переносил, коммит одобрен, только если он предок значения в
///   родителе и значения в родителе каждого такого коммита работы: перенос работы вперёд ничего
///   не одобряет для её приземления, ужесточение другими остаётся в силе. Это в закрытую
///   сторону и строже мира без работы: граница, которую другая работа перенесла вперёд после
///   переноса работы (на другой ветви), одобряет для приземления работы только то, что
///   одобрялось до переноса работы. Отказ называет перенос работы и значения границы.
///
/// Слияние, разрешённое в сторону, ответвлённую до снятия права или ужесточения границы,
/// возвращает снятое, и это выдача слияния: оно шире автоматического слияния родителей
/// (`loosening::reference`, работа w-merge-loosening), его судит приземление (если слияние
/// принадлежит работе) или `unlanded-grant`, а права и граница читаются как есть.
///
/// Нет коммитов работы с выдачами — ровно [`admission::rights_in_force_for`] в родителе
/// приземления. Начальное приземление читает одно состояние и этого не использует.
pub(crate) fn rights_for_landing(
    repo: &Repo,
    landing: &str,
    work: &str,
    profile: Option<&str>,
) -> Result<Rights, Refusal> {
    let parent = format!("{landing}^");
    let earlier = work_range::with_merges(repo, landing, work);
    let own = loosening::work_grants(repo, &earlier).map_err(|error| {
        usage(
            code::TREE_NOT_READ,
            format!(
                "the grants of work {work} before commit {} cannot be read: {error}",
                short(landing)
            ),
        )
    })?;
    if own.is_empty() {
        return admission::rights_in_force_for(repo, &parent, profile).map(Rights::single);
    }
    let skip: Vec<String> = own.iter().map(|grant| grant.commit.clone()).collect();
    let moved: Vec<String> = own
        .iter()
        .filter(|grant| grant.boundary)
        .map(|grant| format!("{}^", grant.commit))
        .collect();
    let records = admission::rights_checked(repo, &parent, &moved, profile, &skip).map_err(
        |refusal| {
            if refusal.code() != code::UNLANDED_GRANT || moved.is_empty() {
                return refusal;
            }
            refused(
                code::UNLANDED_GRANT,
                format!(
                    "{}; a boundary move of work {work} does not count for its own landing: the boundary approves a grant for it only up to its value at the parent of the landing ({}) and up to its value before each move of the work ({}); a boundary that another work moved after the work began approves nothing past those values",
                    refusal.reason(),
                    boundary_value(repo, &parent),
                    own.iter()
                        .filter(|grant| grant.boundary)
                        .map(|grant| format!(
                            "move {}: {}",
                            short(&grant.commit),
                            boundary_value(repo, &format!("{}^", grant.commit))
                        ))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            )
        },
    )?;
    let withheld = own
        .iter()
        .flat_map(|grant| {
            grant
                .rights
                .iter()
                .map(|(who, right)| (who.clone(), right.clone(), grant.commit.clone()))
        })
        .collect();
    Ok(Rights {
        records,
        withheld,
        work: work.to_owned(),
    })
}

/// Граница одобренных выдач в дереве `revision` для текста отказа: короткий хэш, `none` — границы
/// нет или она не разрешается (так её читают права).
fn boundary_value(repo: &Repo, revision: &str) -> String {
    admission::boundary_at(repo, revision)
        .map_or_else(|| "none".to_owned(), |hash| short(&hash).to_owned())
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
