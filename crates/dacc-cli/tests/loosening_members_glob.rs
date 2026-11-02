//! Члены-шаблоны как ручки ослабления (ADR-2026-070, работа w-members-glob): члены сравниваются
//! по тексту, как область. Снятый включающий шаблон и добавленное исключение — `members narrowed`,
//! переписанный шаблон (снятый и добавленный вместе) — `members changed`, переход от всех членов к
//! списку, в том числе к `*`, — `members narrowed`. Добавленный включающий, снятое исключение и
//! пустой список вместо названных строже и трейлера не требуют. Оба пути держат правило: команда
//! commit (хук commit-msg по индексу) и `msg-check --range`.

mod common;

#[path = "support/loosening.rs"]
mod loosening;
use loosening::{loosens, tightens, Change, HEADER};

const SIZE: &str = "r-size\tfile-lines\tlimit=500,test_limit=500";

fn size(members: &str) -> String {
    let reach = if members.is_empty() {
        String::new()
    } else {
        format!(",members={members}")
    };
    format!("{HEADER}{SIZE}{reach}\n")
}

#[test]
fn a_removed_include_pattern_is_narrowed() {
    loosens(
        "glob-include-removed",
        &size("engine-*;tool-*"),
        &Change::Rules(&size("engine-*")),
        "dacc.rules members narrowed",
        &["r-size", "removed `tool-*`"],
    );
}

#[test]
fn an_added_exclusion_is_narrowed() {
    loosens(
        "glob-exclusion-added",
        &size("*"),
        &Change::Rules(&size("*;!engine-*")),
        "dacc.rules members narrowed",
        &["r-size", "added the exclusion `engine-*`"],
    );
}

#[test]
fn a_rewritten_pattern_is_changed_in_both_directions() {
    loosens(
        "glob-rewritten-to-names",
        &size("engine-*"),
        &Change::Rules(&size("engine-core;engine-wal")),
        "dacc.rules members changed",
        &[
            "r-size",
            "removed `engine-*`",
            "added `engine-core`",
            "added `engine-wal`",
        ],
    );
    loosens(
        "glob-rewritten-to-pattern",
        &size("engine-core;engine-wal"),
        &Change::Rules(&size("engine-*")),
        "dacc.rules members changed",
        &["r-size", "removed `engine-core`", "added `engine-*`"],
    );
}

/// Из всех членов в `*` — ручка: текст не доказывает, что шаблон выбирает всех; лишняя ручка
/// допустима.
#[test]
fn going_from_every_member_to_a_list_is_narrowed_even_to_a_star() {
    loosens(
        "glob-from-all-to-star",
        &size(""),
        &Change::Rules(&size("*")),
        "dacc.rules members narrowed",
        &["r-size", "every member -> `*`"],
    );
    loosens(
        "glob-from-all-to-pattern",
        &size(""),
        &Change::Rules(&size("engine-*;!engine-wal")),
        "dacc.rules members narrowed",
        &["r-size", "every member -> `engine-*`, `!engine-wal`"],
    );
}

#[test]
fn a_wider_list_and_an_empty_list_are_free() {
    tightens(
        "glob-include-added",
        &size("engine-*"),
        &Change::Rules(&size("engine-*;tool-*")),
    );
    tightens(
        "glob-exclusion-removed",
        &size("*;!engine-*"),
        &Change::Rules(&size("*")),
    );
    tightens(
        "glob-list-to-all",
        &size("engine-*;!engine-wal"),
        &Change::Rules(&size("")),
    );
    tightens(
        "glob-reordered",
        &size("engine-*;tool-*;!engine-wal"),
        &Change::Rules(&size("!engine-wal;tool-*;engine-*")),
    );
}
