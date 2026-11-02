//! Члены-шаблоны на правилах пилота AngaraBase (работа w-members-glob, ADR-2026-070; пункт E2
//! отчёта пилота): `r-sealed-engine-only` перечисляет 11 имён, `r-unwrap-expect-attr` — 18.
//!
//! Имена членов взяты из снимка пилота `doc/workspace.tsv` (21 член, 2026-11-02), прежние списки
//! — из записей `doc/rule/r-sealed-engine-only.rs` и `doc/rule/r-unwrap-expect-attr.rs`. Тест
//! берёт мерам их настоящие параметры и судит каждого члена снимка настоящим `check_member`: правило
//! действует — крейт-проба даёт нарушение, не действует — молчит. Так множество членов, которых
//! правило судит, сравнивается по поведению, а не по тексту шаблона.
//!
//! Чего тест не доказывает: что запись пилота при замене тоже порождается и собирается — это
//! показано прогоном скана на копии записей пилота, а не здесь.

use dacc_rules::{check_member, Measure, MeasureBuf, Rule};
use std::collections::BTreeSet;
use std::path::Path;

#[path = "support/fixture.rs"]
mod fixture;
use fixture::Fixture;

/// Члены снимка пилота.
const SNAPSHOT: [&str; 21] = [
    "angara-cdc",
    "angara-cli",
    "angara-metrics-dump",
    "angara-registry-dump",
    "angarabase",
    "angarabase-admin",
    "angarabase-pgwire-frame",
    "angarabase-protocol-pg",
    "angarabase-server",
    "chaos-harness",
    "engine-catalog",
    "engine-core",
    "engine-mvcc",
    "engine-observability",
    "engine-protocol-compat",
    "engine-recovery",
    "engine-sql",
    "engine-storage",
    "engine-utils",
    "engine-wal",
    "xtask",
];

/// Прежний список `r-sealed-engine-only`: 11 имён.
const SEALED_LIST: [&str; 11] = [
    "angarabase",
    "angarabase-server",
    "angara-cli",
    "angarabase-admin",
    "angarabase-protocol-pg",
    "angarabase-pgwire-frame",
    "angara-cdc",
    "chaos-harness",
    "angara-registry-dump",
    "angara-metrics-dump",
    "xtask",
];

/// Прежний список `r-unwrap-expect-attr`: 18 имён.
const UNWRAP_LIST: [&str; 18] = [
    "angara-cdc",
    "angara-cli",
    "angara-metrics-dump",
    "angara-registry-dump",
    "angarabase-admin",
    "angarabase-pgwire-frame",
    "angarabase-protocol-pg",
    "angarabase-server",
    "engine-catalog",
    "engine-core",
    "engine-mvcc",
    "engine-observability",
    "engine-protocol-compat",
    "engine-recovery",
    "engine-sql",
    "engine-storage",
    "engine-utils",
    "engine-wal",
];

/// Шаблоны вместо списка `r-sealed-engine-only`: все, кроме крейтов движка.
const SEALED_GLOB: [&str; 2] = ["*", "!engine-*"];

/// Шаблоны вместо списка `r-unwrap-expect-attr`: все, кроме трёх крейтов, у которых атрибута
/// нет (`angarabase` и `chaos-harness` несут allow, у `xtask` его нет).
const UNWRAP_GLOB: [&str; 4] = ["*", "!angarabase", "!chaos-harness", "!xtask"];

/// Тот же состав префиксами: пока новые крейты движка и `angara*` попадают, прочие нет.
const UNWRAP_PREFIXES: [&str; 3] = ["angara-*", "angarabase-*", "engine-*"];

/// Крейт-проба: корень с `sealed::Sealed` и без требуемого атрибута нарушает обе меры пилота.
struct Pilot(Fixture);

impl Pilot {
    fn new() -> Pilot {
        let f = Fixture::new();
        f.file(
            "src/lib.rs",
            "mod sealed { pub trait Sealed {} }\npub struct S;\nimpl sealed::Sealed for S {}\n",
        );
        Pilot(f)
    }

    /// Члены `names`, в которых правило с мерой `measure` и членами `members` действует.
    fn judged(
        &self,
        id: &str,
        measure: &MeasureBuf,
        members: &[&str],
        names: &[&str],
    ) -> BTreeSet<String> {
        let rule = Rule::new(id, measure.clone()).with_members(members);
        names
            .iter()
            .filter(|name| {
                let verdict = check_member(
                    Some(name),
                    &self.0 .0,
                    Path::new("src/lib.rs"),
                    std::slice::from_ref(&rule),
                    &[],
                );
                assert!(
                    !verdict.errors.iter().any(|error| error.contains("invalid")),
                    "{members:?}: {:?}",
                    verdict.errors
                );
                let ours: Vec<&String> = verdict
                    .errors
                    .iter()
                    .filter(|error| error.contains(&format!(": {id}: ")))
                    .collect();
                assert_eq!(ours.len(), verdict.errors.len(), "{:?}", verdict.errors);
                !ours.is_empty()
            })
            .map(|name| (*name).to_owned())
            .collect()
    }
}

fn sealed() -> MeasureBuf {
    Measure::ForbiddenPattern {
        pattern: "sealed::Sealed",
        scope: &["**"],
        production_only: false,
    }
    .to_buf()
    .expect("a valid measure")
}

fn unwrap_attr() -> MeasureBuf {
    Measure::RequiredAttr {
        attr: "#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]",
    }
    .to_buf()
    .expect("a valid measure")
}

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

#[test]
fn the_pilot_lists_have_the_sizes_the_report_names() {
    assert_eq!(SEALED_LIST.len(), 11);
    assert_eq!(UNWRAP_LIST.len(), 18);
    assert_eq!(SNAPSHOT.len(), 21);
    assert!(SEALED_LIST
        .iter()
        .chain(&UNWRAP_LIST)
        .all(|n| SNAPSHOT.contains(n)));
}

/// `r-sealed-engine-only`: `["*", "!engine-*"]` выбирает ровно те 11 членов, что были перечислены.
#[test]
fn one_pair_of_patterns_selects_the_eleven_members_of_the_sealed_rule() {
    let pilot = Pilot::new();
    let by_list = pilot.judged("r-sealed-engine-only", &sealed(), &SEALED_LIST, &SNAPSHOT);
    let by_glob = pilot.judged("r-sealed-engine-only", &sealed(), &SEALED_GLOB, &SNAPSHOT);
    assert_eq!(by_list.len(), 11);
    assert_eq!(by_glob.len(), 11);
    assert_eq!(by_glob, by_list);
    assert!(by_glob.iter().all(|name| !name.starts_with("engine-")));
}

/// `r-unwrap-expect-attr`: четыре элемента вместо 18 имён выбирают те же 18 членов; и запись из
/// трёх префиксов выбирает их же.
#[test]
fn a_short_list_of_patterns_selects_the_eighteen_members_of_the_unwrap_rule() {
    let pilot = Pilot::new();
    let by_list = pilot.judged(
        "r-unwrap-expect-attr",
        &unwrap_attr(),
        &UNWRAP_LIST,
        &SNAPSHOT,
    );
    let by_glob = pilot.judged(
        "r-unwrap-expect-attr",
        &unwrap_attr(),
        &UNWRAP_GLOB,
        &SNAPSHOT,
    );
    let by_prefix = pilot.judged(
        "r-unwrap-expect-attr",
        &unwrap_attr(),
        &UNWRAP_PREFIXES,
        &SNAPSHOT,
    );
    assert_eq!(by_list.len(), 18);
    assert_eq!(by_glob.len(), 18);
    assert_eq!(by_prefix.len(), 18);
    assert_eq!(by_glob, by_list);
    assert_eq!(by_prefix, by_list);
    for left_out in ["angarabase", "chaos-harness", "xtask"] {
        assert!(!by_glob.contains(left_out), "{left_out}");
    }
}

/// Отличие, ради которого шаблон нужен: крейт, появившийся после записи списка, список не
/// покрывает, шаблон покрывает. Список молча теряет его; шаблон — нет.
#[test]
fn a_crate_added_after_the_list_was_written_is_covered_by_the_patterns_only() {
    let pilot = Pilot::new();
    let added = ["engine-new", "angara-new", "angarabase-new", "tool-new"];
    let sealed_list = pilot.judged("r-sealed-engine-only", &sealed(), &SEALED_LIST, &added);
    let sealed_glob = pilot.judged("r-sealed-engine-only", &sealed(), &SEALED_GLOB, &added);
    // Список не знает ни одного нового крейта; шаблон судит все, кроме нового крейта движка.
    assert_eq!(sealed_list, set(&[]));
    assert_eq!(
        sealed_glob,
        set(&["angara-new", "angarabase-new", "tool-new"])
    );

    let unwrap_list = pilot.judged("r-unwrap-expect-attr", &unwrap_attr(), &UNWRAP_LIST, &added);
    let unwrap_glob = pilot.judged("r-unwrap-expect-attr", &unwrap_attr(), &UNWRAP_GLOB, &added);
    let unwrap_prefix = pilot.judged(
        "r-unwrap-expect-attr",
        &unwrap_attr(),
        &UNWRAP_PREFIXES,
        &added,
    );
    assert_eq!(unwrap_list, set(&[]));
    // Исключения называют три крейта, остальное требует атрибута, и новый прочий тоже.
    assert_eq!(unwrap_glob, set(&added));
    // Префиксы покрывают новые крейты движка и `angara*`, но не прочий `tool-new`.
    assert_eq!(
        unwrap_prefix,
        set(&["engine-new", "angara-new", "angarabase-new"])
    );
}
