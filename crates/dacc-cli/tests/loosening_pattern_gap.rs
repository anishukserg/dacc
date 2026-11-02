//! Ограниченный разрыв как ручка ослабления (решение 70, работа w-pattern-gap): любое изменение
//! разрыва — ручка `pattern changed`, потому что более длинный разрыв ловит не меньше, но забирает у
//! прежнего позицию; добавленный вариант с разрывом всегда ручка, добавленный без разрыва — когда его
//! элемент может совпасть с элементом прежнего. Тот же разрыв в другой записи ничего не стоит. Оба пути
//! держат правило: команда commit (хук commit-msg по индексу) и `msg-check --range` по истории.

mod common;

#[path = "support/loosening.rs"]
mod loosening;
use loosening::{loosens, tightens, Change, HEADER};

/// Проекция правил с одним правилом `ForbiddenPattern`; `pattern` — текст значения в проекции.
fn rules(pattern: &str) -> String {
    format!(
        "{HEADER}r-swallow\tforbidden-pattern\tpattern={pattern},scope=src/**,production_only=true\n"
    )
}

#[test]
fn a_gap_of_any_other_size_needs_a_trailer_in_both_directions() {
    loosens(
        "gap-longer",
        &rules("load ( ) ..12 . ok ( )"),
        &Change::Rules(&rules("load ( ) ..13 . ok ( )")),
        "dacc.rules pattern changed",
        &["r-swallow", "`load() ..12 .ok()` -> `load() ..13 .ok()`"],
    );
    loosens(
        "gap-shorter",
        &rules("load ( ) ..12 . ok ( )"),
        &Change::Rules(&rules("load ( ) ..11 . ok ( )")),
        "dacc.rules pattern changed",
        &["r-swallow", "`load() ..12 .ok()` -> `load() ..11 .ok()`"],
    );
}

#[test]
fn inserting_or_removing_a_gap_needs_a_trailer() {
    loosens(
        "gap-insert",
        &rules("load ( ) . ok ( )"),
        &Change::Rules(&rules("load ( ) ..3 . ok ( )")),
        "dacc.rules pattern changed",
        &["r-swallow", "`load().ok()` -> `load() ..3 .ok()`"],
    );
    loosens(
        "gap-remove",
        &rules("load ( ) ..3 . ok ( )"),
        &Change::Rules(&rules("load ( ) . ok ( )")),
        "dacc.rules pattern changed",
        &["r-swallow", "`load() ..3 .ok()` -> `load().ok()`"],
    );
}

/// Тот же шаблон, записанный иначе, и перестановка вариантов трейлера не требуют.
#[test]
fn the_same_gap_written_differently_and_a_reordering_need_no_trailer() {
    tightens(
        "gap-spelling",
        &rules("load ( ) ..12 . ok ( )"),
        &Change::Rules(&rules("load()..12 .ok()")),
    );
    tightens(
        "gap-reorder",
        &rules("a ..3 b | c"),
        &Change::Rules(&rules("c | a ..3 b")),
    );
}

/// Добавленный вариант с разрывом забирает позицию у любого прежнего, даже без общих токенов; без
/// разрыва и без общих токенов — бесплатен.
#[test]
fn an_added_alternative_with_a_gap_needs_a_trailer_and_one_that_cannot_meet_needs_none() {
    loosens(
        "gap-added",
        &rules("a"),
        &Change::Rules(&rules("a | x ..5 y")),
        "dacc.rules pattern changed",
        &[
            "r-swallow",
            "alternative `x ..5 y` can take the position of `a`",
        ],
    );
    tightens(
        "gap-added-apart",
        &rules("a ..3 b"),
        &Change::Rules(&rules("a ..3 b | c d")),
    );
    loosens(
        "gap-added-meeting",
        &rules("a ..3 b"),
        &Change::Rules(&rules("a ..3 b | b x")),
        "dacc.rules pattern changed",
        &[
            "r-swallow",
            "alternative `b x` can take the position of `a ..3 b`",
        ],
    );
}

/// Сужение варианта с разрывом до его непрерывной части: покрыто, но часть может забрать позицию.
#[test]
fn narrowing_a_gapped_alternative_to_a_part_needs_a_trailer() {
    loosens(
        "gap-narrow",
        &rules("a ..3 b"),
        &Change::Rules(&rules("a")),
        "dacc.rules pattern changed",
        &[
            "r-swallow",
            "alternative `a` can take the position of `a ..3 b`",
        ],
    );
}
