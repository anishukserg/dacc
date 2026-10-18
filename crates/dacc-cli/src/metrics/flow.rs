//! Метрики потока (ADR-2026-066, работа w-flow-metrics): что стоит ритуал
//! методологии и где копится очередь. Шесть показателей читаются из журнала и
//! git репозитория и не зависят от часов машины: один и тот же репозиторий
//! даёт один и тот же ответ в любой день.
//!
//! - **Коммиты на работу** — коммиты с трейлером `Dacc-Work: <работа>`,
//!   приходящиеся на приземлённую работу ([`Stage::Landed`]): сумма по таким
//!   работам, делённая на их число; работы, восстановленные из истории, в
//!   выборку не входят — они приземлены не ритуалом.
//! - **Доля служебных коммитов** — коммиты, меняющие только журнал или записи
//!   плана ([`super::history`]), среди всех коммитов HEAD — тех же, что
//!   считает строка `commits: N total`.
//!
//! Окно `--since` ([`super::window`]) сужает четыре показателя, вычисляемых
//! из истории: выборку составляют работы, приземлённые в окне (приземление —
//! запись журнала, внесённая коммитом окна), у них считаются все коммиты с
//! трейлером и цикл от `started` до `landed`, даже если начало лежит до окна;
//! доля служебных коммитов — среди коммитов окна. Приземлённая работа, чьё
//! приземление не привязано к коммиту (прежний файл журнала, рабочее дерево),
//! в ограниченное окно не входит. Захваты, динамика долга и возраст заявок
//! читаются на HEAD и окну не подчиняются.
//! - **Время цикла** — для приземлённой работы разность дат коммитера двух
//!   коммитов: внёсшего запись `started` и внёсшего запись `landed`
//!   ([`super::cycle`]); работа, чьих записей нет в `journal.toml` или в
//!   истории, учтена как неизмеренная.
//! - **Захваты в полёте** — работы, занимающие ёмкость проверки: те же, что
//!   считает `work next` ([`crate::claims::in_flight`]), против
//!   `verification_capacity`.
//! - **Динамика известного долга** — число записей `known` на последних
//!   коммитах, менявших записи правил ([`super::debt`]).
//! - **Возраст заявок** — открытые заявки по числу дней от `opened` до дня
//!   HEAD (дата коммитера, как в шаге срока): не до сегодняшнего дня.

use super::cycle;
use super::debt;
use super::history::{self, Place};
use super::window::Window;
use crate::claims::{self, Flight};
use crate::gate::intake::{date::judged_day, read_all};
use crate::work::{Context, Record};
use dacc_journal::{Event, Stage};
use std::collections::BTreeMap;

/// Коммиты на каждую приземлённую работу, в том числе нулевые.
pub(super) struct PerWork {
    pub(super) by_work: BTreeMap<String, usize>,
}

impl PerWork {
    pub(super) fn landed(&self) -> usize {
        self.by_work.len()
    }

    pub(super) fn commits(&self) -> usize {
        self.by_work.values().sum()
    }

    /// Числа коммитов по возрастанию — выборка для рангов.
    pub(super) fn sorted(&self) -> Vec<u64> {
        let mut counts: Vec<u64> = self.by_work.values().map(|&n| n as u64).collect();
        counts.sort_unstable();
        counts
    }

    /// Работа с наибольшим числом коммитов; при равенстве — первая по имени.
    pub(super) fn busiest(&self) -> Option<(&str, usize)> {
        self.by_work.iter().fold(
            None,
            |best: Option<(&str, usize)>, (work, &count)| match best {
                Some((_, most)) if most >= count => best,
                _ => Some((work.as_str(), count)),
            },
        )
    }

    /// Работы, приземлённые одним коммитом, — цель ADR-2026-063.
    pub(super) fn in_one_commit(&self) -> usize {
        self.by_work.values().filter(|&&n| n == 1).count()
    }

    /// Работы без единого коммита с трейлером.
    pub(super) fn without_commits(&self) -> usize {
        self.by_work.values().filter(|&&n| n == 0).count()
    }
}

/// Служебные коммиты среди всех коммитов HEAD.
pub(super) struct Service {
    pub(super) service: usize,
    pub(super) total: usize,
}

/// Время цикла измеренных работ.
pub(super) struct Cycle {
    /// Приземлённые работы и секунды цикла, по имени работы.
    pub(super) measured: BTreeMap<String, u64>,
    /// Приземлённые работы, чей цикл измерить нельзя.
    pub(super) unmeasured: usize,
}

impl Cycle {
    /// Секунды цикла по возрастанию.
    pub(super) fn sorted(&self) -> Vec<u64> {
        let mut seconds: Vec<u64> = self.measured.values().copied().collect();
        seconds.sort_unstable();
        seconds
    }

    /// Самый долгий цикл; при равенстве — первая работа по имени.
    pub(super) fn slowest(&self) -> Option<(&str, u64)> {
        self.measured.iter().fold(
            None,
            |best: Option<(&str, u64)>, (work, &seconds)| match best {
                Some((_, most)) if most >= seconds => best,
                _ => Some((work.as_str(), seconds)),
            },
        )
    }
}

/// Захваты против ёмкости проверки.
pub(super) struct Claims {
    pub(super) capacity: usize,
    /// `verification_capacity` назван проектом, а не взят по умолчанию.
    pub(super) capacity_set: bool,
    pub(super) flights: Vec<Flight>,
}

/// Открытая заявка и её возраст на день HEAD.
pub(super) struct OpenIntake {
    pub(super) id: String,
    pub(super) opened: Option<String>,
    pub(super) due: String,
    pub(super) age_days: Option<i64>,
}

/// Открытые заявки; нечитаемая запись — причина вместо списка.
pub(super) struct Intakes {
    /// День, на который судится возраст: дата коммитера HEAD (бо́льшая из дат
    /// коммита и его родителя). Нет коммитов — `None`.
    pub(super) judged_day: Option<String>,
    pub(super) open: Result<Vec<OpenIntake>, String>,
}

/// Все метрики потока одного репозитория.
pub(super) struct Flow {
    pub(super) window: Window,
    pub(super) per_work: PerWork,
    pub(super) service: Service,
    pub(super) cycle: Cycle,
    pub(super) claims: Claims,
    pub(super) debt: debt::Trend,
    pub(super) intakes: Intakes,
}

/// Считает метрики потока в окне `window`. `file_events` — события
/// `journal.toml` (с позициями записей), `places` — коммит и время каждой
/// позиции, `works` — работы плана.
pub(super) fn collect(
    context: &Context,
    works: &[(String, Record)],
    file_events: &[Event],
    places: &[Place],
    window: Window,
) -> Flow {
    let repo = &context.repo;
    // Приземление в окне: коммит записи `landed` входит в окно. Вся история
    // не спрашивает места, и работа без места в ней остаётся в выборке.
    let landing_at = cycle::landings(file_events);
    let in_window = |work: &str| {
        let commit = landing_at
            .get(work)
            .and_then(|&at| places.get(at))
            .map(|place| place.commit.as_str());
        window.has(commit)
    };
    let landed: Vec<&str> = works
        .iter()
        .map(|(number, _)| number.as_str())
        .filter(|number| context.journal.stage(number) == Stage::Landed)
        .filter(|number| in_window(number))
        .collect();

    let commits = history::commits(&repo.root, &repo.config, &window);
    let per_work = PerWork {
        by_work: landed
            .iter()
            .map(|&work| {
                (
                    work.to_owned(),
                    commits.by_work.get(work).copied().unwrap_or(0),
                )
            })
            .collect(),
    };

    let measured: BTreeMap<String, u64> = cycle::spans(file_events)
        .into_iter()
        .filter(|span| landed.contains(&span.work.as_str()))
        .filter_map(|span| {
            let began = places.get(span.started)?.time;
            let ended = places.get(span.landed)?.time;
            Some((span.work, u64::try_from(ended - began).unwrap_or(0)))
        })
        .collect();
    let cycle = Cycle {
        unmeasured: landed.len().saturating_sub(measured.len()),
        measured,
    };

    let foreign = claims::foreign(repo);
    let claims = Claims {
        capacity: repo.config.verification_capacity,
        capacity_set: repo.config.verification_capacity_set,
        flights: claims::in_flight(context, works, &foreign),
    };

    Flow {
        per_work,
        service: Service {
            service: commits.service,
            total: window.commits(),
        },
        cycle,
        claims,
        debt: debt::trend(repo),
        intakes: intakes(context),
        window,
    }
}

/// Открытые заявки с возрастом на день HEAD: самые старые первыми, заявки с
/// неизвестным возрастом — последними; при равенстве — по имени.
fn intakes(context: &Context) -> Intakes {
    let repo = &context.repo;
    let today = judged_day(&repo.root, "HEAD");
    let open = read_all(&repo.root, &repo.config).map(|all| {
        let mut open: Vec<OpenIntake> = all
            .iter()
            .filter(|intake| intake.open)
            .map(|intake| OpenIntake {
                id: intake.id.clone(),
                opened: intake.opened.map(|day| day.to_string()),
                due: intake.due.to_string(),
                age_days: today.and_then(|day| intake.age_days(day)),
            })
            .collect();
        open.sort_by(|a, b| {
            b.age_days
                .is_some()
                .cmp(&a.age_days.is_some())
                .then(b.age_days.cmp(&a.age_days))
                .then(a.id.cmp(&b.id))
        });
        open
    });
    Intakes {
        judged_day: today.map(|day| day.to_string()),
        open,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn per_work(counts: &[(&str, usize)]) -> PerWork {
        PerWork {
            by_work: counts.iter().map(|&(w, n)| (w.to_owned(), n)).collect(),
        }
    }

    /// Выборка коммитов на работу: сумма, порядок, работа с наибольшим числом
    /// (при равенстве — первая по имени), работы в один коммит и без коммитов.
    #[test]
    fn commits_per_work_statistics() {
        let sample = per_work(&[("w-b", 3), ("w-a", 3), ("w-c", 1), ("w-d", 0)]);
        assert_eq!((sample.landed(), sample.commits()), (4, 7));
        assert_eq!(sample.sorted(), [0, 1, 3, 3]);
        assert_eq!(sample.busiest(), Some(("w-a", 3)));
        assert_eq!((sample.in_one_commit(), sample.without_commits()), (1, 1));
        assert_eq!(per_work(&[]).busiest(), None);
    }

    /// Самый долгий цикл при равенстве — первая работа по имени.
    #[test]
    fn the_slowest_cycle_ties_go_to_the_first_name() {
        let cycle = Cycle {
            measured: [("w-b", 5), ("w-a", 5), ("w-c", 1)]
                .into_iter()
                .map(|(w, s)| (w.to_owned(), s))
                .collect(),
            unmeasured: 2,
        };
        assert_eq!(cycle.sorted(), [1, 5, 5]);
        assert_eq!(cycle.slowest(), Some(("w-a", 5)));
    }
}
