//! Записи правил пилота A с членами-шаблонами через скан реестра (работа w-members-glob,
//! ADR-2026-070, пункт E2 отчёта пилота): `r-sealed-engine-only` и `r-unwrap-expect-attr`, где
//! список имён заменён шаблонами. Снимок — 21 синтетический член той же формы, что у пилота
//! (окончания в группах `app-*` и `pilot-a-*` выдуманы, порядок прежний). Скан принимает обе записи; когда крейты
//! движка уходят из снимка или исчезает исключённый крейт, скан отказывает, называя правило и
//! элемент, — запись, оставшаяся без предмета, не молчит.
//!
//! Множества членов, которые шаблоны выбирают, сверены с прежними списками в тесте
//! `dacc-rules/tests/members_glob_pilot.rs`.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::format_push_string,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]

use std::fs;
use std::path::{Path, PathBuf};

use dacc_scan::rules::scan_rules;

#[path = "support/rule_fixture.rs"]
mod rule_fixture;
use rule_fixture::fixture;

const SNAPSHOT: [&str; 21] = [
    "app-ant",
    "app-axe",
    "app-mint-dump",
    "app-rune-dump",
    "engine-a",
    "engine-b",
    "engine-c",
    "engine-d",
    "engine-e",
    "engine-f",
    "engine-g",
    "engine-h",
    "engine-i",
    "engine-j",
    "pilot-a",
    "pilot-a-acorn",
    "pilot-a-pearl",
    "pilot-a-sierra",
    "pilot-a-wool-mesh",
    "stress-harness",
    "xtask",
];

const SEALED: &str = r#"
dacc_work::rule!("r-sealed-engine-only",
    origin: crate::adr::adr_direct_plan,
    measure: dacc_rules::Measure::ForbiddenPattern { pattern: "sealed::Sealed", scope: &["**"], production_only: false },
    known: &[],
    members: &["*", "!engine-*"],
);
"#;

const UNWRAP: &str = r##"
dacc_work::rule!("r-unwrap-expect-attr",
    origin: crate::adr::adr_direct_plan,
    measure: dacc_rules::Measure::RequiredAttr { attr: "#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]" },
    known: &[],
    members: &["*", "!pilot-a", "!stress-harness", "!xtask"],
);
"##;

fn registry(tag: &str, snapshot: &[&str]) -> PathBuf {
    let root = fixture(
        tag,
        &[
            ("r-sealed-engine-only.rs", SEALED),
            ("r-unwrap-expect-attr.rs", UNWRAP),
        ],
    );
    write_snapshot(&root, snapshot);
    root
}

fn write_snapshot(root: &Path, names: &[&str]) {
    let mut text = String::from("# порождено cargo dacc emit workspace — не править\n");
    for name in names {
        text.push_str(&format!(
            "{name}\tcrates/{name}\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=\n"
        ));
    }
    fs::write(root.join("workspace.tsv"), text).expect("снимок записан");
}

#[test]
fn the_two_pilot_records_with_patterns_scan_against_the_pilot_snapshot() {
    let root = registry("pilot-members", &SNAPSHOT);
    let rules = scan_rules(&root).expect("the pilot records scan");
    assert_eq!(rules.len(), 2);
    let by_id = |id: &str| rules.iter().find(|r| r.id == id).expect(id);
    assert_eq!(by_id("r-sealed-engine-only").members, ["*", "!engine-*"]);
    assert_eq!(
        by_id("r-unwrap-expect-attr").members,
        ["*", "!pilot-a", "!stress-harness", "!xtask"]
    );
}

/// Крейты движка ушли из рабочего пространства: исключение `!engine-*` ничего не убирает.
#[test]
fn the_sealed_rule_is_refused_when_no_engine_crate_is_left() {
    let names: Vec<&str> = SNAPSHOT
        .iter()
        .copied()
        .filter(|name| !name.starts_with("engine-"))
        .collect();
    let root = registry("pilot-no-engine", &names);
    let message = scan_rules(&root).expect_err("a dead exclusion").to_string();
    assert!(message.contains("r-sealed-engine-only"), "{message}");
    assert!(message.contains("`!engine-*`"), "{message}");
}

/// Исключённый крейт переименован: `!xtask` ничего не убирает, и опечатка в исключении видна сразу.
#[test]
fn the_unwrap_rule_is_refused_when_an_excluded_crate_is_gone() {
    let names: Vec<&str> = SNAPSHOT.iter().copied().filter(|n| *n != "xtask").collect();
    let root = registry("pilot-no-xtask", &names);
    let message = scan_rules(&root).expect_err("a dead exclusion").to_string();
    assert!(message.contains("r-unwrap-expect-attr"), "{message}");
    assert!(message.contains("`!xtask`"), "{message}");
}
