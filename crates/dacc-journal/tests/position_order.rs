//! Порядок свёртки — позиция события, а не его время (решение 2026-057,
//! работа w-journal-position-order): сначала файлы прежнего формата, затем
//! `journal.toml` по номеру записи как числу.

use dacc_journal::{
    fold, fold_sequence, format, place_appended, read_dir, read_file, Event, Journal, Kind, Stage,
    Subject, Violation,
};
use std::path::Path;

const TREE: &str = "0123456789abcdef0123456789abcdef01234567";

/// События из текста `journal.toml`: файл каждого — `journal.toml#<номер>`.
fn parse(text: &str) -> Result<Vec<Event>, String> {
    format::parse_events(text)
        .map_err(|error| format!("строка {}: {}", error.line, error.reason))?
        .iter()
        .enumerate()
        .map(|(index, record)| Event::from_entry(record, index))
        .collect()
}

fn started(work: &str, at: &str) -> String {
    format!("[[events]]\nevent = \"started\"\nwork = \"{work}\"\nat = \"{at}\"\n")
}

fn gate(work: &str, at: &str) -> String {
    format!(
        "[[events]]\nevent = \"gate\"\nwork = \"{work}\"\nat = \"{at}\"\ngate = \"commit\"\n\
         tree = \"{TREE}\"\npassed = \"1\"\ntotal = \"1\"\nskipped = \"none\"\nattacks = \"1\"\n\
         msrv = \"1.83.0\"\n"
    )
}

fn landed(work: &str, at: &str) -> String {
    format!(
        "[[events]]\nevent = \"landed\"\nwork = \"{work}\"\nat = \"{at}\"\n\
         commit = \"{TREE}\"\ntree = \"{TREE}\"\n"
    )
}

fn closed(slice: &str, at: &str) -> String {
    format!("[[events]]\nevent = \"closed\"\nslice = \"{slice}\"\nat = \"{at}\"\n")
}

/// Часы машины, записавшей gate и landed, отстают от часов машины, записавшей
/// started: по времени проверка раньше начала, по позиции — после него.
#[test]
fn skewed_clock_does_not_reorder_a_valid_history() {
    let text = [
        closed("s-other", "2026-10-01T10:00:00Z"),
        started("w-skew", "2026-10-01T12:00:00Z"),
        gate("w-skew", "2026-10-01T11:00:00Z"),
        landed("w-skew", "2026-10-01T11:00:01Z"),
    ]
    .concat();
    let (journal, violations) = fold(&parse(&text).expect("журнал разбирается"), &[], &[]);
    assert!(violations.is_empty(), "{violations:?}");
    assert_eq!(journal.stage("w-skew"), Stage::Landed);
}

/// Записи 9 и 10 с одним временем и одним видом различимы только позицией:
/// строка `journal.toml#10` меньше `journal.toml#9`, число 10 — больше 9.
#[test]
fn record_ten_follows_record_nine_numerically() {
    let at = "2026-10-01T10:00:00Z";
    let mut text = String::new();
    for work in ["w-a", "w-b", "w-c"] {
        text += &started(work, at);
        text += &gate(work, at);
        text += &landed(work, at);
    }
    text += &closed("s-x", at); // запись 9
    text += &closed("s-x", at); // запись 10: повторное закрытие
    let events = parse(&text).expect("журнал разбирается");
    assert_eq!(events.len(), 11);
    let (journal, violations) = fold(&events, &[], &[]);
    assert_eq!(
        journal.closed_slices.get("s-x").map(String::as_str),
        Some("journal.toml#9"),
        "срез закрыла запись 9"
    );
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert_eq!(violations[0].file, "journal.toml#10");
}

/// Прежние файлы идут раньше `journal.toml` при любом порядке передачи, а
/// `journal.toml` — по номеру записи, как бы ни лежали события в срезе.
#[test]
fn legacy_files_precede_journal_toml_regardless_of_slice_order() {
    // Прежнее событие позже по времени, но раньше по положению.
    let legacy = Event::new(
        Subject::Slice("s-old".to_owned()),
        "2026-10-02T00:00:00Z".to_owned(),
        Kind::Closed,
    );
    let text = [
        closed("s-old", "2026-09-01T00:00:00Z"),
        started("w-new", "2026-09-01T00:00:00Z"),
    ]
    .concat();
    let mut events = parse(&text).expect("журнал разбирается");
    events.reverse();
    events.insert(0, legacy.clone());
    let (journal, violations) = fold(&events, &[], &[]);
    assert_eq!(
        journal.closed_slices.get("s-old"),
        Some(&legacy.file),
        "срез закрыл прежний файл"
    );
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert_eq!(violations[0].file, "journal.toml#0");
    assert_eq!(journal.stage("w-new"), Stage::Started);
}

/// Прежний порядок: время, вид события, имя файла.
fn old_order(events: &[Event]) -> Vec<&Event> {
    let rank = |kind: &Kind| match kind {
        Kind::Started { .. } => 0,
        Kind::Gate { .. } => 1,
        Kind::Landed { .. } | Kind::Abandoned { .. } => 2,
        Kind::Closed | Kind::Void { .. } => 3,
    };
    let mut ordered: Vec<&Event> = events.iter().collect();
    ordered.sort_by(|a, b| {
        (a.at.as_str(), rank(&a.kind), a.file.as_str()).cmp(&(
            b.at.as_str(),
            rank(&b.kind),
            b.file.as_str(),
        ))
    });
    ordered
}

fn violations_text(violations: &[Violation]) -> Vec<String> {
    violations
        .iter()
        .map(|v| format!("{}: {}", v.file, v.reason))
        .collect()
}

/// Эквивалентность на живых данных: свёртка журнала этого репозитория по
/// прежнему порядку (время, вид, файл) и по позиции даёт то же состояние каждой
/// работы и каждого среза и те же (пустые) нарушения. Тест не хрупок: он
/// сверяет два порядка между собой, а не фиксирует число событий.
#[test]
fn real_journal_folds_identically_under_old_and_position_order() {
    let doc = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../doc");
    let (mut events, mut read_violations) =
        read_file(&doc.join("journal.toml")).expect("journal.toml читается");
    let (legacy, legacy_violations) = read_dir(&doc.join("journal")).expect("doc/journal читается");
    events.extend(legacy);
    read_violations.extend(legacy_violations);
    assert!(read_violations.is_empty(), "{read_violations:?}");
    assert_ne!(events, Vec::new(), "журнал проекта не пуст");

    let (new, new_violations) = fold(&events, &[], &[]);
    let (old, old_violations) = fold_sequence(&old_order(&events), &[], &[]);

    assert!(new_violations.is_empty(), "{new_violations:?}");
    assert_eq!(
        violations_text(&old_violations),
        violations_text(&new_violations)
    );
    let snapshot = |journal: &Journal| format!("{journal:?}");
    assert_eq!(new.works, old.works);
    assert_eq!(new.closed_slices, old.closed_slices);
    assert_eq!(snapshot(&new), snapshot(&old));
}

/// Новое событие встаёт в конец `journal.toml` под следующим номером записи,
/// даже если его время раньше уже записанных.
#[test]
fn appended_events_take_the_next_entry_numbers() {
    let mut events = parse(&started("w-a", "2026-10-01T12:00:00Z")).expect("журнал разбирается");
    let fresh = vec![
        Event::new(
            Subject::Work("w-a".to_owned()),
            "2026-10-01T11:00:00Z".to_owned(),
            Kind::Abandoned {
                reason: "часы отстают".to_owned(),
            },
        ),
        Event::new(
            Subject::Slice("s-a".to_owned()),
            "2026-10-01T11:00:00Z".to_owned(),
            Kind::Closed,
        ),
    ];
    events.extend(place_appended(&events, fresh));
    assert_eq!(events[1].file, "journal.toml#1");
    assert_eq!(events[2].file, "journal.toml#2");
    let (journal, violations) = fold(&events, &[], &[]);
    assert!(violations.is_empty(), "{violations:?}");
    assert_eq!(journal.stage("w-a"), Stage::Abandoned);
}
