//! Время цикла работы: от события `started` до события `landed` одной работы.
//!
//! Позицию задаёт журнал, время — git, а не часы. События журнала упорядочены
//! позицией записи `journal.toml#N` (ADR-2026-057), а `at` события — время
//! машины, на которой его записали: часы разных машин расходятся, а один
//! вызов `work done` пишет все три события одной секундой. Поэтому цикл
//! работы — разность дат коммитера двух коммитов: того, чья история впервые
//! содержит запись `started`, и того, чья — запись `landed`. Дату коммита,
//! внёсшего запись, даёт [`super::history::journal_places`]; здесь — разбор
//! самих событий и сведение в выборку.

use dacc_journal::{Event, Kind, Subject};
use std::collections::{BTreeMap, BTreeSet};

/// Работа, чьи события `started` и `landed` стоят в `journal.toml`: позиции
/// записей (номера `N` в `journal.toml#N`).
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Span {
    pub(super) work: String,
    pub(super) started: usize,
    pub(super) landed: usize,
}

/// Что журнал даёт метрикам потока.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Inputs {
    /// Приземления, не отменённые `void`.
    pub(crate) landings: usize,
    /// Из них названные исполнителем.
    pub(crate) named: usize,
    /// Работы с началом и приземлением в `journal.toml` — выборка времени цикла.
    pub(crate) spans: usize,
}

/// Номер записи `journal.toml#N`; прежний файл события номера не имеет.
pub(super) fn entry(event: &Event) -> Option<usize> {
    event.file.strip_prefix("journal.toml#")?.parse().ok()
}

/// События без отменённых и без самих `void`, в порядке позиции: прежние
/// файлы первыми (в порядке, в каком даны), затем записи по номеру.
fn live(events: &[Event]) -> Vec<&Event> {
    let voided: BTreeSet<&str> = events
        .iter()
        .filter_map(|event| match &event.kind {
            Kind::Void { voids, .. } => Some(voids.as_str()),
            Kind::Started { .. }
            | Kind::Gate { .. }
            | Kind::Landed { .. }
            | Kind::Abandoned { .. }
            | Kind::Closed => None,
        })
        .collect();
    let mut kept: Vec<&Event> = events
        .iter()
        .filter(|event| !matches!(event.kind, Kind::Void { .. }))
        .filter(|event| !voided.contains(event.file.as_str()))
        .collect();
    kept.sort_by_key(|event| entry(event).map_or((0, 0), |at| (1, at)));
    kept
}

/// Работы с началом и приземлением в `journal.toml`, по позиции приземления.
/// Работа без события `started` в записи (приземлена по истории или в прежних
/// файлах) выборки не даёт: её цикл неизвестен, а не нулевой.
pub(super) fn spans(events: &[Event]) -> Vec<Span> {
    let mut started: BTreeMap<&str, usize> = BTreeMap::new();
    let mut out = Vec::new();
    for event in live(events) {
        let (Subject::Work(work), Some(at)) = (&event.subject, entry(event)) else {
            continue;
        };
        match &event.kind {
            Kind::Started { .. } => {
                started.entry(work.as_str()).or_insert(at);
            }
            Kind::Landed { .. } => {
                if let Some(begin) = started.remove(work.as_str()) {
                    out.push(Span {
                        work: work.clone(),
                        started: begin,
                        landed: at,
                    });
                }
            }
            Kind::Abandoned { .. } => {
                started.remove(work.as_str());
            }
            Kind::Gate { .. } | Kind::Closed | Kind::Void { .. } => {}
        }
    }
    out
}

/// Позиция записи приземления каждой работы в `journal.toml`: окно метрик
/// относит работу к себе по коммиту, внёсшему эту запись. Приземление без
/// номера записи (прежний файл) позиции не имеет; повторное приземление
/// работы не сдвигает первое.
pub(super) fn landings(events: &[Event]) -> BTreeMap<String, usize> {
    let mut at = BTreeMap::new();
    for event in live(events) {
        if let (Subject::Work(work), Kind::Landed { .. }, Some(position)) =
            (&event.subject, &event.kind, entry(event))
        {
            at.entry(work.clone()).or_insert(position);
        }
    }
    at
}

/// Данные журнала, которые нужны метрикам потока (требование `l4-flow-metrics`
/// уровней судит их наличие, а не значения).
pub(crate) fn inputs(events: &[Event]) -> Inputs {
    let landed: Vec<&Event> = live(events)
        .into_iter()
        .filter(|event| matches!(event.kind, Kind::Landed { .. }))
        .collect();
    Inputs {
        landings: landed.len(),
        named: landed
            .iter()
            .filter(|event| {
                matches!(
                    &event.kind,
                    Kind::Landed {
                        executor: Some(_),
                        ..
                    }
                )
            })
            .count(),
        spans: spans(events).len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dacc_journal::{Evidence, GateVerdict};

    const TREE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn at(index: usize, work: &str, kind: Kind) -> Event {
        let mut event = Event::new(
            Subject::Work(work.to_owned()),
            "2026-10-10T10:00:00Z".to_owned(),
            kind,
        );
        event.file = format!("journal.toml#{index}");
        event
    }

    fn started() -> Kind {
        Kind::Started { executor: None }
    }

    fn landed(executor: Option<&str>) -> Kind {
        Kind::Landed {
            commit: TREE.to_owned(),
            tree: TREE.to_owned(),
            evidence: Evidence::Gate,
            proofs: Vec::new(),
            executor: executor.map(str::to_owned),
        }
    }

    fn gate() -> Kind {
        Kind::Gate {
            gate: "commit".to_owned(),
            tree: TREE.to_owned(),
            verdict: GateVerdict::Prose("GATE OK".to_owned()),
            executor: None,
        }
    }

    /// Начало и конец одной работы — пара позиций; чужие события и gate между
    /// ними пару не меняют; работа без конца в выборку не входит.
    #[test]
    fn a_span_pairs_the_start_and_the_landing_of_one_work() {
        let events = [
            at(0, "w-1", started()),
            at(1, "w-2", started()),
            at(2, "w-1", gate()),
            at(3, "w-1", landed(Some("a-x"))),
        ];
        assert_eq!(
            spans(&events),
            vec![Span {
                work: "w-1".to_owned(),
                started: 0,
                landed: 3
            }]
        );
    }

    /// Позиция — число записи, не порядок в переданном списке и не строка:
    /// `#10` стоит после `#9`.
    #[test]
    fn positions_are_numbers_not_list_order() {
        let events = [at(10, "w-1", landed(None)), at(9, "w-1", started())];
        let found = spans(&events);
        assert_eq!((found[0].started, found[0].landed), (9, 10));
    }

    /// Отменённое `void` событие не считается: повтор `started` после слияния
    /// не сдвигает начало, а отменённое приземление не даёт пары.
    #[test]
    fn voided_events_are_ignored() {
        let void = |index: usize, target: &str| {
            at(
                index,
                "w-1",
                Kind::Void {
                    voids: target.to_owned(),
                    reason: "повтор".to_owned(),
                },
            )
        };
        let events = [
            at(0, "w-1", started()),
            at(1, "w-1", landed(None)),
            void(2, "journal.toml#1"),
        ];
        assert!(spans(&events).is_empty());
        assert_eq!(inputs(&events).landings, 0);
    }

    /// Приземление без начала в записи — не выборка; снятая работа тоже.
    #[test]
    fn a_landing_without_a_start_has_no_cycle() {
        let events = [
            at(0, "w-1", landed(Some("a-x"))),
            at(1, "w-2", started()),
            at(
                2,
                "w-2",
                Kind::Abandoned {
                    reason: "не нужна".to_owned(),
                },
            ),
        ];
        assert!(spans(&events).is_empty());
        assert_eq!(
            inputs(&events),
            Inputs {
                landings: 1,
                named: 1,
                spans: 0
            }
        );
    }

    /// Позиция приземления — запись `landed` в `journal.toml`; приземление
    /// прежним файлом позиции не имеет, отменённое `void` не считается, а
    /// повторное не сдвигает первое.
    #[test]
    fn a_landing_has_the_position_of_its_journal_entry() {
        let mut legacy = at(0, "w-9", landed(None));
        legacy.file = "journal/2026-w-9-landed.toml".to_owned();
        let void = at(
            6,
            "w-3",
            Kind::Void {
                voids: "journal.toml#5".to_owned(),
                reason: "повтор".to_owned(),
            },
        );
        let events = [
            at(1, "w-1", started()),
            at(2, "w-1", landed(None)),
            at(3, "w-1", landed(None)),
            at(4, "w-2", landed(Some("a-x"))),
            at(5, "w-3", landed(None)),
            void,
            legacy,
        ];
        let found = landings(&events);
        assert_eq!(
            found.into_iter().collect::<Vec<_>>(),
            [("w-1".to_owned(), 2), ("w-2".to_owned(), 4)]
        );
    }
}
