//! Члены-шаблоны в записи `rule!` (работа w-members-glob, ADR-2026-070): скан берёт элементы
//! `members` литералами, проверяет их тем же разбором, что и проекцию, и судит против членов
//! снимка рабочего пространства `workspace.tsv`.
//!
//! - каждый включающий шаблон выбирает хотя бы одного члена снимка, независимо от исключений;
//! - каждое исключение убирает хотя бы одного члена, которого выбрали включающие; исключение,
//!   ничего не убирающее, мёртвое (так же, как у области, w-scope-glob-empty);
//! - правило, у которого после исключений не осталось ни одного члена, ничего не судит;
//! - вердикт не зависит от порядка элементов.
//!
//! Отказ называет файл записи, правило и элемент; без снимка шаблоны так же неизвестны, как имена.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(
    clippy::format_push_string,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::indexing_slicing, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use std::fs;
use std::path::{Path, PathBuf};

use dacc_scan::rules::scan_rules;

#[path = "support/rule_fixture.rs"]
mod rule_fixture;
use rule_fixture::fixture;

const SIZE: &str = "dacc_rules::Measure::FileLines { limit: 500, test_limit: 500 }";
const ORIGIN: &str = "origin: crate::adr::adr_direct_plan";

/// Члены снимка: ядро движка, один инструмент и приложение.
const SNAPSHOT: [&str; 5] = ["engine-core", "engine-wal", "tool-a", "app", "xtask"];

fn write_snapshot(root: &Path, names: &[&str]) {
    let mut text = String::from("# порождено cargo dacc emit workspace — не править\n");
    for name in names {
        text.push_str(&format!(
            "{name}\tcrates/{name}\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=\n"
        ));
    }
    fs::write(root.join("workspace.tsv"), text).expect("снимок записан");
}

/// Запись с `members` из элементов `members`.
fn record(members: &[&str]) -> String {
    let list: Vec<String> = members.iter().map(|m| format!("{m:?}")).collect();
    format!(
        "dacc_work::rule!(\"r-x\", {ORIGIN}, measure: {SIZE}, known: &[], members: &[{}],);",
        list.join(", ")
    )
}

fn root_of(tag: &str, members: &[&str], snapshot: &[&str]) -> PathBuf {
    let root = fixture(tag, &[("r-x.rs", &record(members))]);
    write_snapshot(&root, snapshot);
    root
}

/// Скан принимает запись и отдаёт элементы как записаны.
fn accepted(tag: &str, members: &[&str]) {
    let root = root_of(tag, members, &SNAPSHOT);
    let rules = scan_rules(&root).unwrap_or_else(|e| panic!("{tag}: {members:?}: {e}"));
    assert_eq!(rules[0].members, members, "{tag}");
}

/// Скан отказывает; сообщение называет файл записи, правило и каждую из `needles`.
fn refused(tag: &str, members: &[&str], snapshot: &[&str], needles: &[&str]) -> String {
    let root = root_of(tag, members, snapshot);
    let file = root.join("rule/r-x.rs").display().to_string();
    let message = scan_rules(&root)
        .expect_err(&format!("{tag}: {members:?} принято"))
        .to_string();
    assert!(message.contains(&file), "{tag}: нет файла: {message}");
    assert!(message.contains("r-x"), "{tag}: нет правила: {message}");
    for needle in needles {
        assert!(message.contains(needle), "{tag}: нет «{needle}»: {message}");
    }
    message
}

// --- принято ---

#[test]
fn patterns_are_read_as_literals_and_kept_as_written() {
    accepted("glob-prefix", &["engine-*"]);
    accepted("glob-all-but", &["*", "!engine-*"]);
    accepted("glob-question", &["engine-???", "tool-?", "!engine-wal"]);
    accepted("glob-mixed", &["app", "engine-*", "!engine-wal", "tool-*"]);
    // Имя без знаков значит то же и принимается как раньше.
    accepted("glob-plain", &["app", "xtask"]);
}

/// Включающий живёт, пока выбирает члена снимка, даже если исключение убирает его: второй
/// включающий и первый исключения не зависят друг от друга.
#[test]
fn an_include_is_live_when_it_selects_a_member_even_if_an_exclusion_removes_it() {
    accepted("live-include-removed", &["engine-*", "tool-*", "!tool-*"]);
    accepted(
        "live-two-includes-one-member",
        &["engine-*", "engine-wal", "!engine-core"],
    );
}

/// Каждое исключение живо само по себе: вложенное исключение рядом с широким не становится
/// мёртвым.
#[test]
fn a_nested_exclusion_beside_a_wide_one_is_live() {
    accepted("live-nested", &["*", "!engine-*", "!engine-wal"]);
    accepted("live-overlap", &["engine-*", "!engine-w*", "!engine-wal"]);
}

// --- мёртвый включающий ---

#[test]
fn an_include_that_selects_no_member_is_refused_and_named() {
    let message = refused(
        "dead-include",
        &["engine-*", "driver-*"],
        &SNAPSHOT,
        &["`driver-*`", "workspace snapshot"],
    );
    assert!(!message.contains("`engine-*`"), "{message}");
    // Шаблон с `?`: длина считается.
    refused("dead-question", &["engine-?"], &SNAPSHOT, &["`engine-?`"]);
    // Шаблон, подходящий только части имени, не выбирает члена: имя целиком.
    refused("dead-substring", &["ngine-*"], &SNAPSHOT, &["`ngine-*`"]);
    refused("dead-middle", &["*-core-*"], &SNAPSHOT, &["`*-core-*`"]);
}

/// Имя без знаков, которого нет в снимке, отказывает прежним текстом.
#[test]
fn a_plain_name_absent_from_the_snapshot_keeps_its_message() {
    refused(
        "dead-name",
        &["app", "gamma"],
        &SNAPSHOT,
        &[
            "the member `gamma` is not in the workspace snapshot",
            "members: engine-core, engine-wal, tool-a, app, xtask",
        ],
    );
}

/// Пустой снимок: ни один шаблон ничего не выберет.
#[test]
fn a_star_selects_nothing_in_an_empty_snapshot() {
    refused("dead-empty-snapshot", &["*"], &[], &["`*`"]);
}

// --- мёртвое исключение ---

#[test]
fn an_exclusion_that_removes_nothing_is_refused_and_named() {
    // Цель исключения вообще не в снимке.
    refused(
        "dead-exclusion-absent",
        &["engine-*", "!driver-*"],
        &SNAPSHOT,
        &["`!driver-*`", "removes no member"],
    );
    // Цель в снимке, но включающие её не выбрали: исключать нечего.
    refused(
        "dead-exclusion-unselected",
        &["engine-*", "!app"],
        &SNAPSHOT,
        &["`!app`", "removes no member"],
    );
    refused(
        "dead-exclusion-unselected-glob",
        &["engine-*", "!tool-?"],
        &SNAPSHOT,
        &["`!tool-?`"],
    );
    // Рядом с живым исключением мёртвое остаётся мёртвым.
    refused(
        "dead-exclusion-beside-live",
        &["*", "!engine-wal", "!ghost"],
        &SNAPSHOT,
        &["`!ghost`"],
    );
}

/// Исключение, чья цель уже снята другим исключением, живо: считается то, что выбрали
/// включающие, а не остаток после других исключений.
#[test]
fn an_exclusion_whose_target_another_exclusion_also_removes_is_live() {
    accepted("live-same-target", &["*", "!engine-wal", "!engine-w*"]);
}

// --- пустой итог ---

#[test]
fn a_rule_left_with_no_member_is_refused() {
    // Каждый элемент жив сам по себе, итог пуст.
    refused(
        "empty-result",
        &["engine-*", "!engine-*"],
        &SNAPSHOT,
        &["no member", "`engine-*`"],
    );
    refused("empty-result-star", &["*", "!*"], &SNAPSHOT, &["no member"]);
    refused(
        "empty-result-two",
        &["engine-core", "engine-wal", "!engine-core", "!engine-wal"],
        &SNAPSHOT,
        &["no member"],
    );
    refused(
        "empty-result-covered",
        &["engine-*", "tool-a", "!engine-*", "!tool-?"],
        &SNAPSHOT,
        &["no member"],
    );
}

// --- синтаксис через скан ---

/// Тот же разбор, что у проекции: негодный элемент отказывает скан раньше сверки со снимком.
#[test]
fn a_bad_element_is_refused_by_the_scan_with_the_reason() {
    for (tag, members, needle) in [
        ("syntax-double-star", &["engine-**"][..], "`**`"),
        ("syntax-class", &["engine-[ab]"], "`[`"),
        ("syntax-brace", &["engine-{a,b}"], "`{`"),
        ("syntax-slash", &["engine/core"], "`/`"),
        ("syntax-space", &["engine core"], "` `"),
        ("syntax-bang-late", &["engine-a!"], "first"),
        ("syntax-bare-bang", &["engine-*", "!"], "nothing"),
        ("syntax-no-include", &["!engine-*"], "no include"),
        ("syntax-twice", &["engine-*", "engine-*"], "twice"),
        ("syntax-empty-element", &[""], "member name"),
    ] {
        let root = root_of(tag, members, &SNAPSHOT);
        let message = scan_rules(&root)
            .expect_err(&format!("{tag}: {members:?} принято"))
            .to_string();
        assert!(message.contains(needle), "{tag}: нет «{needle}»: {message}");
        assert!(
            message.contains(&root.join("rule/r-x.rs").display().to_string()),
            "{tag}: {message}"
        );
    }
}

// --- без снимка ---

#[test]
fn patterns_without_a_snapshot_are_refused_like_names() {
    let root = fixture("no-snapshot", &[("r-x.rs", &record(&["*", "!engine-*"]))]);
    let message = scan_rules(&root).expect_err("no snapshot").to_string();
    assert!(
        message.contains("no workspace snapshot") && message.contains("cargo dacc emit workspace"),
        "{message}"
    );
}

// --- порядок ---

fn permutations(items: &[&'static str]) -> Vec<Vec<&'static str>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut out = Vec::new();
    for i in 0..items.len() {
        let mut rest = items.to_vec();
        let head = rest.remove(i);
        for mut tail in permutations(&rest) {
            tail.insert(0, head);
            out.push(tail);
        }
    }
    out
}

/// Вердикт не зависит от порядка: каждая перестановка здорового списка принимается, каждая
/// перестановка списка с одним мёртвым элементом отказывает и называет именно его.
#[test]
fn the_verdict_does_not_depend_on_the_order_of_the_elements() {
    let healthy = ["engine-*", "tool-*", "!engine-wal", "!tool-?"];
    let perms = permutations(&healthy);
    assert_eq!(perms.len(), 24);
    for (n, members) in perms.iter().enumerate() {
        accepted(&format!("order-ok-{n}"), members);
    }
    let one_dead = ["engine-*", "tool-*", "!engine-wal", "!ghost"];
    for (n, members) in permutations(&one_dead).iter().enumerate() {
        refused(
            &format!("order-dead-{n}"),
            members,
            &SNAPSHOT,
            &["`!ghost`"],
        );
    }
    let empty = ["engine-*", "tool-*", "!engine-*", "!tool-*"];
    for (n, members) in permutations(&empty).iter().enumerate() {
        refused(
            &format!("order-empty-{n}"),
            members,
            &SNAPSHOT,
            &["no member"],
        );
    }
}
