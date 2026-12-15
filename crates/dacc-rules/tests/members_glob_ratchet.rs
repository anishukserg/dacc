//! Храповик членов-шаблонов (работа w-members-glob, ADR-2026-070, решение 5): члены сравниваются по
//! тексту, как область (решения 68 и 70), и без попытки понять смысл шаблона.
//!
//! - добавленный включающий или снятое исключение — строже, бесплатно;
//! - снятый включающий (новый список непуст) и добавленное исключение — `members narrowed`,
//!   подробность называет элемент;
//! - снятый и добавленный включающий вместе (переписанный шаблон) — `members changed`;
//! - из пустого списка (все члены) в непустой — ручка, из непустого в пустой — бесплатно.
//!
//! Что `["engine-*"]` и `["engine-core", "engine-wal"]` ловят одни и те же крейты, храповик не
//! вычисляет: переход между ними ручка в обе стороны.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use dacc_rules::{Loosening, MeasureBuf, Rule};

fn size() -> MeasureBuf {
    MeasureBuf::parse("file-lines", "limit=500,test_limit=500").expect("a valid measure")
}

fn rule(members: &[&str]) -> Rule {
    Rule::new("r-size", size()).with_members(members)
}

/// Ручки перехода `old` -> `new` строками `<ручка>: <подробность>`.
fn knobs(old: &[&str], new: &[&str]) -> Vec<String> {
    rule(old)
        .loosened_by(&rule(new))
        .into_iter()
        .map(|Loosening { knob, detail }| format!("{knob}: {detail}"))
        .collect()
}

fn free(old: &[&str], new: &[&str]) {
    assert_eq!(knobs(old, new), Vec::<String>::new(), "{old:?} -> {new:?}");
}

// --- бесплатно ---

#[test]
fn an_added_include_or_a_removed_exclusion_is_free() {
    free(&["engine-*"], &["engine-*", "tool-*"]);
    free(&["engine-*"], &["engine-*", "engine-core"]);
    free(&["*", "!engine-*"], &["*"]);
    free(&["*", "!engine-*", "!app-*"], &["*", "!engine-*"]);
    free(&["a", "!a-b"], &["a", "c", "d"]);
}

#[test]
fn an_unchanged_list_in_any_order_is_free() {
    free(&["engine-*"], &["engine-*"]);
    free(
        &["engine-*", "tool-*", "!engine-wal"],
        &["!engine-wal", "tool-*", "engine-*"],
    );
    free(&[], &[]);
}

/// Из непустого списка в пустой — «все члены»: шире, строже, бесплатно.
#[test]
fn going_from_named_members_to_every_member_is_free() {
    free(&["engine-*"], &[]);
    free(&["*", "!engine-*"], &[]);
    free(&["core"], &[]);
}

// --- members narrowed ---

#[test]
fn a_removed_include_is_narrowed_and_names_the_element() {
    assert_eq!(
        knobs(&["engine-*", "tool-*"], &["engine-*"]),
        ["members narrowed: removed `tool-*`"]
    );
    assert_eq!(
        knobs(&["engine-*", "tool-*", "app"], &["app"]),
        [
            "members narrowed: removed `engine-*`",
            "members narrowed: removed `tool-*`"
        ]
    );
    // Прежние имена без знаков: убранное имя — тот же отказ, что и был.
    assert_eq!(
        knobs(&["core", "query"], &["core"]),
        ["members narrowed: removed `query`"]
    );
}

#[test]
fn an_added_exclusion_is_narrowed_and_names_the_element() {
    assert_eq!(
        knobs(&["*"], &["*", "!engine-*"]),
        ["members narrowed: added the exclusion `engine-*`"]
    );
    assert_eq!(
        knobs(
            &["*", "!engine-*"],
            &["*", "!engine-*", "!app-?", "!tool-*"]
        ),
        [
            "members narrowed: added the exclusion `app-?`",
            "members narrowed: added the exclusion `tool-*`"
        ]
    );
}

/// Снятый включающий и добавленное исключение вместе — обе ручки сужения, по одной на элемент.
#[test]
fn a_removed_include_together_with_an_added_exclusion_is_one_narrowed_knob_each() {
    assert_eq!(
        knobs(&["engine-*", "tool-*"], &["engine-*", "!engine-wal"]),
        [
            "members narrowed: removed `tool-*`",
            "members narrowed: added the exclusion `engine-wal`"
        ]
    );
}

/// Из пустого списка (все члены) в непустой — одна ручка, в том числе в `["*"]`: лишняя ручка
/// допустима, потому что текст `*` не доказывает, что он выбирает всех.
#[test]
fn going_from_every_member_to_a_list_is_narrowed_even_to_a_star() {
    assert_eq!(
        knobs(&[], &["engine-*", "!engine-wal"]),
        ["members narrowed: every member -> `engine-*`, `!engine-wal`"]
    );
    assert_eq!(
        knobs(&[], &["*"]),
        ["members narrowed: every member -> `*`"]
    );
    assert_eq!(
        knobs(&[], &["a", "b"]),
        ["members narrowed: every member -> `a`, `b`"]
    );
}

// --- members changed ---

/// Переписанный шаблон: снято одно, добавлено другое — несравнимо, одна ручка в обе стороны. Что
/// `engine-*` выбирает те же крейты, что и два имени, храповик не вычисляет.
#[test]
fn a_rewritten_include_is_one_changed_knob_in_both_directions() {
    assert_eq!(
        knobs(&["engine-*"], &["engine-core", "engine-wal"]),
        ["members changed: removed `engine-*`, added `engine-core`, added `engine-wal`"]
    );
    assert_eq!(
        knobs(&["engine-core", "engine-wal"], &["engine-*"]),
        ["members changed: removed `engine-core`, removed `engine-wal`, added `engine-*`"]
    );
    assert_eq!(
        knobs(&["engine-*"], &["engine-?*"]),
        ["members changed: removed `engine-*`, added `engine-?*`"]
    );
}

/// Прежние имена без знаков: из одних в другие — переписанный список, а не «убрано то, что было».
#[test]
fn replacing_plain_names_by_other_names_is_changed_not_narrowed() {
    assert_eq!(
        knobs(&["core"], &["query", "util"]),
        ["members changed: removed `core`, added `query`, added `util`"]
    );
}

/// Сужение вместе с расширением несравнимо, как у области: тот же ответ для добавленного
/// исключения при добавленном включающем и для переписанного исключения.
#[test]
fn a_narrowing_together_with_a_widening_is_changed() {
    assert_eq!(
        knobs(&["engine-*"], &["engine-*", "tool-*", "!engine-wal"]),
        ["members changed: added the exclusion `engine-wal`, added `tool-*`"]
    );
    assert_eq!(
        knobs(&["*", "!engine-*"], &["*", "!tool-*"]),
        ["members changed: added the exclusion `tool-*`, removed the exclusion `engine-*`"]
    );
    assert_eq!(
        knobs(&["engine-*", "!engine-wal"], &["tool-*", "!engine-wal2"]),
        [
            "members changed: removed `engine-*`, added the exclusion `engine-wal2`, added `tool-*`, removed the exclusion `engine-wal`"
        ]
    );
}

// --- мелочи ---

/// Порядок и повторы текстов ничего не меняют.
#[test]
fn the_order_of_the_elements_does_not_change_the_knobs() {
    assert_eq!(
        knobs(&["engine-*", "tool-*", "!a"], &["!a", "!b", "engine-*"]),
        knobs(&["!a", "tool-*", "engine-*"], &["engine-*", "!b", "!a"]),
    );
}

/// Ручки членов идут после ручек меры и перед ручками области и тестовых путей.
#[test]
fn the_member_knobs_follow_the_measure_and_precede_the_scope() {
    let old = Rule::new("r", size())
        .with_members(&["engine-*", "tool-*"])
        .with_scope(&["src/**", "src/io/**"]);
    let new = Rule::new(
        "r",
        MeasureBuf::parse("file-lines", "limit=900,test_limit=500").expect("valid"),
    )
    .with_members(&["engine-*"])
    .with_scope(&["src/**"]);
    let got: Vec<String> = old
        .loosened_by(&new)
        .into_iter()
        .map(|k| format!("{}: {}", k.knob, k.detail))
        .collect();
    assert_eq!(
        got,
        [
            "limit raised: limit 500 -> 900",
            "members narrowed: removed `tool-*`",
            "scope narrowed: removed `src/io/**`",
        ]
    );
}
