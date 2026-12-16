//! Храповик ограниченного разрыва `..N` (решение 70, работа w-pattern-gap): более длинный разрыв ловит
//! не меньше, но забирает у прежнего позицию (`a ..1 b` и `a ..2 b` на `a x a b`), поэтому любое
//! изменение разрыва — ручка `pattern changed`, и сообщение называет пару.
//!
//! Покрытие: элемент-разрыв покрывает только разрыв с тем же N. Захват позиции: если у нового
//! варианта есть разрыв, ручка всегда; если разрыв только у прежнего, ручка, когда какой-то элемент
//! нового может совпасть с каким-то элементом прежнего; без разрывов отношение прежнее.

use crate::loosen::pattern_knob;
use crate::pattern::Pattern;
use crate::pattern_ratchet_search_tests::occurrences;
use crate::scan::parse_file;
use crate::variant::Variant;

fn variant(text: &str) -> Variant {
    let pattern = Pattern::parse(text).unwrap_or_else(|e| panic!("{text:?}: {e}"));
    assert_eq!(pattern.variants().len(), 1, "{text:?} is one variant");
    pattern.variants()[0].clone()
}

fn shown(text: &str) -> String {
    Pattern::parse(text)
        .unwrap_or_else(|e| panic!("{text:?}: {e}"))
        .display()
}

fn assert_free(old: &str, new: &str) {
    assert_eq!(
        pattern_knob(old, new),
        None,
        "`{old}` -> `{new}` costs a knob"
    );
}

/// Переход стоит ручки `pattern changed`; подробность начинается с пары шаблонов в каноническом виде.
fn assert_costs(old: &str, new: &str) -> String {
    let knob = pattern_knob(old, new).unwrap_or_else(|| panic!("`{old}` -> `{new}` is free"));
    assert_eq!(knob.knob, "pattern changed", "`{old}` -> `{new}`");
    let pair = format!("`{}` -> `{}`", shown(old), shown(new));
    assert!(
        knob.detail.starts_with(&pair),
        "`{old}` -> `{new}`: the detail names the pair {pair}: {}",
        knob.detail
    );
    knob.detail
}

/// Переход стоит ручки, и подробность называет вариант нового, что забирает позицию, и вариант прежнего.
fn assert_takes(old: &str, new: &str, new_variant: &str, old_variant: &str) {
    let detail = assert_costs(old, new);
    let want = format!(
        "alternative `{}` can take the position of `{}`",
        shown(new_variant),
        shown(old_variant)
    );
    assert!(detail.contains(&want), "`{old}` -> `{new}`: {detail}");
}

// --- покрытие: разрыв покрывает только такой же ---

#[test]
fn a_gap_covers_only_a_gap_of_the_same_size() {
    assert!(variant("a ..3 b").is_part_of(&variant("a ..3 b")));
    assert!(!variant("a ..3 b").is_part_of(&variant("a ..4 b")));
    assert!(!variant("a ..4 b").is_part_of(&variant("a ..3 b")));
    assert!(!variant("a ..1 b").is_part_of(&variant("a ..2 b")));
    assert!(!variant("a ..2 b").is_part_of(&variant("a ..1 b")));
}

#[test]
fn a_gap_inserted_or_removed_is_never_a_part_of_the_other() {
    assert!(!variant("a ..3 b").is_part_of(&variant("a b")));
    assert!(!variant("a b").is_part_of(&variant("a ..3 b")));
    assert!(!variant("a ..3 b").is_part_of(&variant("a x b")));
}

#[test]
fn a_contiguous_window_of_a_gapped_variant_is_a_part_of_it() {
    assert!(variant("a").is_part_of(&variant("a ..3 b")));
    assert!(variant("b").is_part_of(&variant("a ..3 b")));
    assert!(variant("b c").is_part_of(&variant("a ..3 b c")));
    assert!(variant("a ..3 b").is_part_of(&variant("a ..3 b c")));
    assert!(variant("a ..3 b").is_part_of(&variant("x a ..3 b y")));
    assert!(!variant("a c").is_part_of(&variant("a ..3 b c")));
}

// --- захват позиции ---

fn takes(added: &str, old: &str) -> bool {
    variant(added).can_take_position_of(&variant(old))
}

/// Разрыв у нового варианта: ручка всегда, даже без общих токенов.
#[test]
fn a_new_variant_with_a_gap_can_take_the_position_of_any_old_one() {
    assert!(takes("x ..5 y", "a"));
    assert!(takes("x ..1 y", "a b c"));
    assert!(takes("a ..3 b", "a ..3 b"));
    assert!(takes("a ..1 b", "c ..2 d"));
    assert!(takes("x ..5 y", "x ..5 y z"));
}

/// Разрыв только у прежнего: ручка, когда какой-то элемент нового может совпасть с элементом прежнего.
#[test]
fn a_new_variant_without_a_gap_takes_the_position_of_a_gapped_one_when_an_element_can_meet() {
    assert!(takes("a", "a ..3 b"));
    assert!(takes("b", "a ..3 b"));
    assert!(takes("b x", "a ..3 b"));
    assert!(takes("x a", "a ..3 b"));
    assert!(takes("x b y", "a ..3 b"));
    assert!(!takes("c d", "a ..3 b"));
    assert!(!takes("c", "a ..3 b"));
    // Элемент `c` нового есть и в прежнем: они могут встретиться.
    assert!(takes("c d e", "a ..3 b c"));
}

/// Без разрывов отношение прежнее.
#[test]
fn the_relation_without_gaps_is_the_old_one() {
    assert!(takes("a b", "b c"));
    assert!(takes("x a b", "a b"));
    assert!(takes("; unsafe {", "unsafe {"));
    assert!(!takes("a b", "c d"));
    assert!(takes("a b", "b"));
    assert!(!takes("a", "a b"));
    assert!(!takes("a b", "a b"));
}

// --- ручка pattern changed ---

#[test]
fn a_gap_of_a_different_size_costs_a_knob_in_both_directions() {
    assert_costs("a ..3 b", "a ..4 b");
    assert_costs("a ..4 b", "a ..3 b");
    assert_costs("a ..1 b", "a ..64 b");
    assert_costs("a ..64 b", "a ..1 b");
    assert_costs("a ..2 b ..2 c", "a ..2 b ..3 c");
}

#[test]
fn inserting_or_removing_a_gap_costs_a_knob() {
    assert_costs("a b", "a ..3 b");
    assert_costs("a ..3 b", "a b");
    assert_costs("a x b", "a ..3 b");
    assert_costs("a ..3 b", "a x b");
}

#[test]
fn narrowing_a_gapped_variant_to_a_part_of_it_costs_a_knob_and_names_the_pair() {
    assert_takes("a ..3 b", "a", "a", "a ..3 b");
    assert_takes("a ..3 b", "b", "b", "a ..3 b");
    assert_takes("a ..3 b c", "b c", "b c", "a ..3 b c");
}

#[test]
fn a_variant_with_a_gap_added_to_a_pattern_costs_a_knob_even_with_no_token_in_common() {
    assert_takes("a", "a | x ..5 y", "x ..5 y", "a");
    assert_takes("a | b", "a | b | x ..1 y", "x ..1 y", "a");
    assert_takes("a ..3 b", "a ..3 b | x ..1 y", "x ..1 y", "a ..3 b");
}

#[test]
fn a_variant_without_a_gap_added_next_to_a_gapped_one_costs_a_knob_only_when_an_element_can_meet() {
    assert_free("a ..3 b", "a ..3 b | c d");
    assert_free("a ..3 b", "a ..3 b | c");
    assert_free("x ..3 y", "x ..3 y | q r s");
    assert_takes("a ..3 b", "a ..3 b | b x", "b x", "a ..3 b");
    assert_takes("a ..3 b", "a ..3 b | q a", "q a", "a ..3 b");
    assert_takes("a ..3 b", "a ..3 b | a", "a", "a ..3 b");
}

#[test]
fn what_stays_free_with_a_gap() {
    assert_free("a ..3 b", "a ..3 b");
    assert_free("a ..3 b | c", "c | a ..3 b");
    assert_free("a ..3 b | c ..2 d", "c ..2 d | a ..3 b");
    assert_free("a ..3 b | x y", "a ..3 b | x y | p q");
    // Пара «оба варианта есть в обоих шаблонах» не судится, как и без разрыва.
    assert_free("a ..3 b | b ..2 a", "b ..2 a | a ..3 b");
}

#[test]
fn a_gapped_variant_among_the_kept_ones_does_not_cost_a_knob_when_the_pair_is_in_both() {
    assert_free("x ..1 y | a", "a | x ..1 y");
    assert_costs("x ..1 y | a", "x ..1 y | a | z ..1 w");
}

#[test]
fn the_measures_with_a_pattern_carry_the_gap_knob() {
    use crate::MeasureBuf;
    let forbidden = |pattern: &str| MeasureBuf::ForbiddenPattern {
        pattern: pattern.to_owned(),
        scope: vec!["src/**".to_owned()],
        production_only: false,
    };
    let knobs = forbidden("a ..2 b").loosened_by(&forbidden("a ..3 b"));
    assert_eq!(knobs.len(), 1, "{knobs:?}");
    assert_eq!(knobs[0].knob, "pattern changed");
    assert!(
        knobs[0].detail.starts_with("`a ..2 b` -> `a ..3 b`"),
        "{}",
        knobs[0].detail
    );
    assert!(forbidden("a ..2 b")
        .loosened_by(&forbidden("a ..2 b"))
        .is_empty());
    let marker = |pattern: &str| MeasureBuf::MarkerNear {
        pattern: pattern.to_owned(),
        marker: "OK:".to_owned(),
        window: 1,
        scope: vec!["src/**".to_owned()],
        production_only: true,
    };
    assert_eq!(marker("a ..2 b").loosened_by(&marker("a ..1 b")).len(), 1);
    let inventory = |pattern: &str| MeasureBuf::PatternInventory {
        pattern: pattern.to_owned(),
        scope: vec!["src/**".to_owned()],
        production_only: true,
        mode: "exact".to_owned(),
    };
    assert_eq!(inventory("a b").loosened_by(&inventory("a ..3 b")).len(), 1);
}

// --- причина правила: более длинный разрыв забирает позицию ---

/// На `a x a b` шаблон `a ..1 b` даёт вхождение `a b` (с третьего токена), а `a ..2 b` — всё
/// `a x a b`: вхождение начинается раньше. Ловит оно столько же, но место сдвинулось, и окно пометки
/// `MarkerNear` уходит вместе с ним.
#[test]
fn a_longer_gap_catches_the_same_count_but_moves_the_occurrence() {
    let parsed = parse_file("a\nx\na\nb\n").expect("lexes");
    let at = |text: &str| occurrences(&Pattern::parse(text).expect("pattern"), &parsed, false);
    assert_eq!(at("a ..1 b"), [(2, 2)]);
    assert_eq!(at("a ..2 b"), [(0, 4)]);
    assert_costs("a ..1 b", "a ..2 b");
}
