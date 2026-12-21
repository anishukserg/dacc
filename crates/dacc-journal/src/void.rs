//! Отмена событий (ADR-2026-057, «Компенсация»): журнал только дописывается,
//! поэтому ошибочную запись — например, повтор `started` после слияния двух
//! веток — не стирают, а отменяют дописанным событием `void`.
//!
//! `void` называет позицию `journal.toml#<N>` и причину. Свёртка исключает
//! названное событие до автомата, а сами `void` в автомат не попадают. Отмена
//! законна, только если названное событие стоит раньше неё и является обычной
//! записью `journal.toml`. Иначе отмена — нарушение, и она ничего не скрывает.
//! Повторная отмена одной позиции безвредна: два клона могли отменить один
//! повтор, и слияние не должно выдавать это за поломку.

use crate::event::{Event, Kind};
use crate::fold::{entry_number, Violation};
use std::collections::BTreeSet;

/// События без отменённых и без самих `void`, и нарушения плохих отмен.
/// `ordered` — события в порядке свёртки: «раньше» означает «левее».
pub(crate) fn resolve<'a>(ordered: &[&'a Event]) -> (Vec<&'a Event>, Vec<Violation>) {
    let mut hidden = BTreeSet::new();
    let mut violations = Vec::new();
    for (index, event) in ordered.iter().enumerate() {
        let Kind::Void { voids, .. } = &event.kind else {
            continue;
        };
        match target(ordered, index, voids) {
            Ok(found) => {
                hidden.insert(found);
            }
            Err(reason) => violations.push(Violation {
                file: event.file.clone(),
                reason,
            }),
        }
    }
    let kept = ordered
        .iter()
        .enumerate()
        .filter(|(index, event)| {
            !hidden.contains(index) && !matches!(event.kind, Kind::Void { .. })
        })
        .map(|(_, event)| *event)
        .collect();
    (kept, violations)
}

/// Индекс отменяемого события или причина, по которой отмена нарушена.
fn target(ordered: &[&Event], at: usize, voids: &str) -> Result<usize, String> {
    if entry_number(voids).is_none() {
        return Err(format!(
            "void names `{voids}`, which is not a journal.toml#<N> position"
        ));
    }
    let Some(found) = ordered.iter().position(|event| event.file == voids) else {
        return Err(format!(
            "void names {voids}, but the journal has no such event"
        ));
    };
    if found >= at {
        return Err(format!(
            "void names {voids}, which is not earlier than the void itself"
        ));
    }
    if ordered
        .get(found)
        .is_some_and(|event| matches!(event.kind, Kind::Void { .. }))
    {
        return Err(format!("void names {voids}, which is itself a void"));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use crate::event::{Event, Kind, Subject};
    use crate::fold::{fold, place_appended, Stage};

    fn at(second: u32) -> String {
        format!("2026-10-09T09:00:{second:02}Z")
    }

    fn work(kind: Kind) -> Event {
        Event::new(Subject::Work("w-1".to_owned()), at(0), kind)
    }

    /// События в позициях `journal.toml#0…` в данном порядке.
    fn placed(kinds: Vec<Kind>) -> Vec<Event> {
        place_appended(&[], kinds.into_iter().map(work).collect())
    }

    fn violated(events: &[Event]) -> Vec<String> {
        let (_, violations) = fold(events, &[], &[]);
        violations.into_iter().map(|v| v.file).collect()
    }

    fn void_kind(position: &str) -> Kind {
        Kind::Void {
            voids: position.to_owned(),
            reason: "повтор после слияния".to_owned(),
        }
    }

    /// Событие несёт предмет отменяемого: work или slice, и читается обратно.
    #[test]
    fn void_round_trips_with_the_subject_of_the_voided_event() {
        for subject in [
            Subject::Work("w-1".to_owned()),
            Subject::Slice("s-1".to_owned()),
        ] {
            let written = Event::new(subject, at(0), void_kind("journal.toml#3"));
            let table = written.to_table();
            assert!(table.contains("event = \"void\""), "{table}");
            let records = crate::format::parse_events(&table).unwrap();
            let read = Event::from_entry(&records[0], 0).unwrap();
            assert_eq!(read.subject, written.subject);
            assert_eq!(read.kind, written.kind);
        }
    }

    /// Причина обязательна, чужие поля отвергаются с именем поля.
    #[test]
    fn void_without_a_reason_or_with_extra_fields_is_refused() {
        let base = "[[events]]\nevent = \"void\"\nwork = \"w-1\"\nat = \"2026-10-09T09:00:00Z\"\nvoids = \"journal.toml#0\"\n";
        let read = |text: &str| {
            let records = crate::format::parse_events(text).unwrap();
            Event::from_entry(&records[0], 0)
        };
        read(&format!("{base}reason = \"x\"\n")).unwrap();
        assert!(read(base).unwrap_err().contains("reason"));
        let extra = read(&format!("{base}reason = \"x\"\ngate = \"commit\"\n"));
        assert!(extra.unwrap_err().contains("gate"));
    }

    #[test]
    fn a_duplicate_start_violates_the_fold_without_void() {
        let events = placed(vec![
            Kind::Started { executor: None },
            Kind::Started { executor: None },
        ]);
        assert_eq!(violated(&events), ["journal.toml#1"]);
    }

    /// Отмена скрывает названное событие: свёртка проходит, стадия — по
    /// оставшимся событиям.
    #[test]
    fn void_hides_the_named_event() {
        let events = placed(vec![
            Kind::Started { executor: None },
            Kind::Started { executor: None },
            void_kind("journal.toml#1"),
        ]);
        let (journal, violations) = fold(&events, &[], &[]);
        assert!(violations.is_empty(), "{violations:?}");
        assert_eq!(journal.stage("w-1"), Stage::Started);
        assert_eq!(journal.last_event["w-1"], "journal.toml#0");
    }

    /// Отмена не скрывает события, если у неё нет цели: отмена пустой позиции —
    /// нарушение, и повтор остаётся виден свёртке.
    #[test]
    fn void_of_a_missing_position_is_a_violation() {
        let events = placed(vec![
            Kind::Started { executor: None },
            Kind::Started { executor: None },
            void_kind("journal.toml#9"),
        ]);
        let files = violated(&events);
        assert!(files.contains(&"journal.toml#1".to_owned()), "{files:?}");
        assert!(files.contains(&"journal.toml#2".to_owned()), "{files:?}");
    }

    /// Отмена будущего события — нарушение: void отменяет только прошлое.
    #[test]
    fn void_of_a_later_event_is_a_violation() {
        let events = placed(vec![
            Kind::Started { executor: None },
            void_kind("journal.toml#2"),
            Kind::Started { executor: None },
        ]);
        let files = violated(&events);
        assert!(files.contains(&"journal.toml#1".to_owned()), "{files:?}");
        assert!(files.contains(&"journal.toml#2".to_owned()), "{files:?}");
    }

    #[test]
    fn void_of_itself_is_a_violation() {
        let events = placed(vec![
            Kind::Started { executor: None },
            void_kind("journal.toml#1"),
        ]);
        assert_eq!(violated(&events), ["journal.toml#1"]);
    }

    /// Отменить отмену нельзя: иначе отменённое событие вернулось бы в журнал
    /// молча, без нового события-восстановления.
    #[test]
    fn void_of_a_void_is_a_violation() {
        let events = placed(vec![
            Kind::Started { executor: None },
            Kind::Started { executor: None },
            void_kind("journal.toml#1"),
            void_kind("journal.toml#2"),
        ]);
        assert_eq!(violated(&events), ["journal.toml#3"]);
    }

    /// Позиция, не являющаяся записью journal.toml, отменой не называется.
    #[test]
    fn void_of_a_legacy_file_is_a_violation() {
        let events = placed(vec![
            Kind::Started { executor: None },
            void_kind("w-1/20261009T090000Z-started.toml"),
        ]);
        assert_eq!(violated(&events), ["journal.toml#1"]);
    }

    /// Два клона отменили один повтор — слияние даёт две отмены одной позиции,
    /// и это не поломка.
    #[test]
    fn repeated_void_of_one_position_is_harmless() {
        let events = placed(vec![
            Kind::Started { executor: None },
            Kind::Started { executor: None },
            void_kind("journal.toml#1"),
            void_kind("journal.toml#1"),
        ]);
        assert_eq!(violated(&events), Vec::<String>::new());
    }

    /// Порядок — позиция, а не время: отмена с более ранним временем, но
    /// позже в файле, всё равно отменяет.
    #[test]
    fn void_order_is_the_position_not_the_time() {
        let mut events = placed(vec![
            Kind::Started { executor: None },
            Kind::Started { executor: None },
            void_kind("journal.toml#1"),
        ]);
        events[2].at = "2026-01-01T00:00:00Z".to_owned();
        assert_eq!(violated(&events), Vec::<String>::new());
    }
}
