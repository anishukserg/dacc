//! Замок журнала (ADR-2026-076, работа w-tool-tree-compat): ключи каждого вида события, которые
//! пишет инструмент. Журнал разбирается строго (`Event::from_record`: лишнее, недостающее или
//! неверно записанное поле — ошибка), а читает его сборка реестра, закреплённая в дереве, —
//! не инструмент. Инструмент новее дерева, записавший в журнал ключ, которого закреплённая
//! сборка не знает, ломает сборку проекта: журнал не сворачивается.
//!
//! `crates/dacc-journal` с v1.0.0 не менялся, и отключать пока нечего. Тест держит это: он
//! перечисляет ключи каждого вида события, как их пишет `Event::to_text` на событии со всеми
//! необязательными полями. Новый ключ — красный тест. Сообщение говорит, что делать.
//!
//! Чего тест не доказывает: что ключи, которых здесь нет, не пишутся мимо `Event` (журнал
//! пишет только `Event::to_table`, и тест `journal_merge` и калитка читают его так же строго).

use dacc_journal::{format, Event, Evidence, GateVerdict, Kind, Proof, Subject};

const AT: &str = "2026-11-03T10:00:00Z";
const TREE: &str = "0123456789abcdef0123456789abcdef01234567";

/// Что делать с новым ключом.
const RULE: &str = "A new key of a journal event may be written only when the tree pins dacc-work of a version that reads it: the journal is parsed strictly (crates/dacc-journal/src/event.rs, Event::from_record rejects a field it does not know) and it is read by the build pinned in the tree, not by the tool. Put the writing of the new key behind the pin of the tree (the dacc-work version in Cargo.lock, as version::commit_pins_tool_below does for the rules), and only then change this list.";

fn work() -> Subject {
    Subject::Work("w-probe".to_owned())
}

/// Событие вида и ключи, которые оно пишет.
type Written = (&'static str, Event, &'static [&'static str]);

/// Событие `landed` со всеми необязательными полями.
fn landed(evidence: Evidence, proofs: Vec<Proof>) -> Kind {
    Kind::Landed {
        commit: TREE.to_owned(),
        tree: TREE.to_owned(),
        evidence,
        proofs,
        executor: Some("a-probe".to_owned()),
    }
}

/// Событие каждого вида со всеми необязательными полями, и ключи, которые оно пишет. Порядок
/// ключей — порядок записи в файле.
fn written() -> Vec<Written> {
    let mut all = started_and_gates();
    all.extend(landings());
    all.extend(abandoned_void_closed_bootstrap());
    all
}

fn started_and_gates() -> Vec<Written> {
    vec![
        (
            "started",
            Event::new(
                work(),
                AT.to_owned(),
                Kind::Started {
                    executor: Some("a-probe".to_owned()),
                },
            ),
            &["event", "work", "at", "executor"],
        ),
        (
            "gate, structured verdict",
            Event::new(
                work(),
                AT.to_owned(),
                Kind::Gate {
                    gate: "commit".to_owned(),
                    tree: TREE.to_owned(),
                    verdict: GateVerdict::Structured {
                        passed: 1,
                        total: 2,
                        skipped: vec!["levels".to_owned()],
                        attacks: 3,
                        msrv: Some("1.99.1".to_owned()),
                    },
                    executor: Some("a-probe".to_owned()),
                },
            ),
            &[
                "event", "work", "at", "gate", "tree", "passed", "total", "skipped", "attacks",
                "msrv", "executor",
            ],
        ),
        (
            "gate, structured verdict without the optional parts",
            Event::new(
                work(),
                AT.to_owned(),
                Kind::Gate {
                    gate: "commit".to_owned(),
                    tree: TREE.to_owned(),
                    verdict: GateVerdict::Structured {
                        passed: 1,
                        total: 2,
                        skipped: Vec::new(),
                        attacks: 3,
                        msrv: None,
                    },
                    executor: None,
                },
            ),
            &[
                "event", "work", "at", "gate", "tree", "passed", "total", "attacks",
            ],
        ),
        (
            "gate, prose verdict",
            Event::new(
                work(),
                AT.to_owned(),
                Kind::Gate {
                    gate: "commit".to_owned(),
                    tree: TREE.to_owned(),
                    verdict: GateVerdict::Prose("GATE OK".to_owned()),
                    executor: Some("a-probe".to_owned()),
                },
            ),
            &["event", "work", "at", "gate", "tree", "verdict", "executor"],
        ),
    ]
}

fn landings() -> Vec<Written> {
    vec![
        (
            "landed, with every proof",
            Event::new(
                work(),
                AT.to_owned(),
                landed(
                    Evidence::History,
                    vec![
                        Proof::RedBefore("t".to_owned()),
                        Proof::Mutation("m".to_owned()),
                        Proof::AntiVacuum("a".to_owned()),
                    ],
                ),
            ),
            &[
                "event",
                "work",
                "at",
                "commit",
                "tree",
                "evidence",
                "red_before",
                "mutation_proof",
                "anti_vacuum",
                "executor",
            ],
        ),
        (
            "landed, the minimum",
            Event::new(
                work(),
                AT.to_owned(),
                Kind::Landed {
                    commit: TREE.to_owned(),
                    tree: TREE.to_owned(),
                    evidence: Evidence::Gate,
                    proofs: Vec::new(),
                    executor: None,
                },
            ),
            &["event", "work", "at", "commit", "tree"],
        ),
    ]
}

fn abandoned_void_closed_bootstrap() -> Vec<Written> {
    vec![
        (
            "abandoned",
            Event::new(
                work(),
                AT.to_owned(),
                Kind::Abandoned {
                    reason: "r".to_owned(),
                },
            ),
            &["event", "work", "at", "reason"],
        ),
        (
            "void",
            Event::new(
                work(),
                AT.to_owned(),
                Kind::Void {
                    voids: "journal.toml#3".to_owned(),
                    reason: "r".to_owned(),
                },
            ),
            &["event", "work", "at", "voids", "reason"],
        ),
        (
            "closed",
            Event::new(
                Subject::Slice("s-probe".to_owned()),
                AT.to_owned(),
                Kind::Closed,
            ),
            &["event", "slice", "at"],
        ),
        (
            "bootstrap landing",
            Event::new(work(), AT.to_owned(), landed(Evidence::Gate, Vec::new())).bootstrapped(),
            &[
                "event",
                "work",
                "at",
                "commit",
                "tree",
                "executor",
                "bootstrap",
            ],
        ),
    ]
}

/// Ключи файла события в порядке записи.
fn keys(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| line.split_once(" = ").map(|(key, _)| key.to_owned()))
        .collect()
}

/// Вид события из списка: исчерпывающее сопоставление. Новый вариант `Kind` не компилируется
/// здесь, и тот, кто его добавляет, видит замок.
fn named(kind: &Kind) -> &'static str {
    match kind {
        Kind::Started { .. } => "started",
        Kind::Gate { .. } => "gate",
        Kind::Landed { .. } => "landed",
        Kind::Abandoned { .. } => "abandoned",
        Kind::Closed => "closed",
        Kind::Void { .. } => "void",
    }
}

/// Инструмент пишет в каждый вид события ровно перечисленные ключи.
#[test]
fn the_tool_writes_only_the_listed_keys() {
    for (what, event, expected) in written() {
        let actual = keys(&event.to_text());
        let want: Vec<String> = expected.iter().map(|key| (*key).to_owned()).collect();
        assert_eq!(
            actual,
            want,
            "the keys of the journal event `{what}` ({}) changed. {RULE}",
            named(&event.kind)
        );
        // Запись таблицы журнала несёт те же ключи под заголовком.
        let table = event.to_table();
        assert!(table.starts_with("[[events]]\n"), "{table}");
        assert_eq!(keys(&table), want, "{what}");
    }
}

/// Каждый вид события из списка читается тем же разбором, каким его читает закреплённая сборка.
#[test]
fn every_written_event_is_read_back() {
    let mut kinds = Vec::new();
    for (what, event, _) in written() {
        let record = format::parse(&event.to_text()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let read =
            Event::from_record(&event.file, &record).unwrap_or_else(|e| panic!("{what}: {e}"));
        assert_eq!(read, event, "{what}");
        kinds.push(named(&event.kind));
    }
    for kind in ["started", "gate", "landed", "abandoned", "closed", "void"] {
        assert!(kinds.contains(&kind), "вид события {kind} не перечислен");
    }
}

/// Причина замка: разбор строгий. Если когда-нибудь он станет терпимым к неизвестному ключу,
/// этот тест покраснеет, и замок можно будет ослабить решением, а не молча.
#[test]
fn the_reader_refuses_a_key_it_does_not_know() {
    let (_, event, _) = written().remove(0);
    let text = format!("{}note = \"a key of a later release\"\n", event.to_text());
    let record = format::parse(&text).expect("текст разбирается как запись");
    let refused = Event::from_record(&event.file, &record);
    assert!(refused.is_err(), "{refused:?}");
}
