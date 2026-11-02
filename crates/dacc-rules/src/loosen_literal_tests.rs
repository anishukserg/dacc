//! Храповик атома в шаблоне (решение 70, работа w-pattern-string-literal): новый шаблон не мягче
//! прежнего, если каждый литерал, пойманный прежним атомом, пойман новым; любой иной переход —
//! ручка `pattern changed`, и сообщение называет прежний и новый шаблон.

use crate::loosen::pattern_knob;
use crate::pattern::Pattern;
use crate::MeasureBuf;

fn shown(text: &str) -> String {
    Pattern::parse(text)
        .unwrap_or_else(|e| panic!("{text:?}: {e}"))
        .display()
}

/// Переход бесплатен: ручки нет.
fn assert_free(old: &str, new: &str) {
    assert_eq!(
        pattern_knob(old, new),
        None,
        "`{old}` -> `{new}` costs a knob"
    );
}

/// Переход стоит ручки `pattern changed`, и её подробность называет прежний и новый шаблон
/// каноническим текстом.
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

#[test]
fn an_exact_atom_to_its_prefix_costs_nothing_and_back_costs_a_knob() {
    assert_free(r#""a""#, r#""a"*"#);
    assert_costs(r#""a"*"#, r#""a""#);
}

#[test]
fn a_shorter_prefix_catches_more_and_a_longer_one_less() {
    assert_free(r#""ab""#, r#""a"*"#);
    assert_free(r#""ab"*"#, r#""a"*"#);
    assert_free(r#""abc""#, r#""ab"*"#);
    assert_costs(r#""a"*"#, r#""ab""#);
    assert_costs(r#""a"*"#, r#""ab"*"#);
    assert_costs(r#""ab""#, r#""abc"*"#);
    // Начало, но не с начала значения, не подходит.
    assert_costs(r#""ab""#, r#""b"*"#);
}

#[test]
fn an_exact_atom_replacing_a_prefix_one_costs_a_knob_whatever_the_value() {
    for new in [r#""a""#, r#""ab""#, r#""abc""#, r#"i"a""#, r#"i"ab""#] {
        assert_costs(r#""a"*"#, new);
    }
}

#[test]
fn a_folded_atom_replacing_a_case_sensitive_one_costs_nothing_and_back_costs_a_knob() {
    assert_free(r#""a""#, r#"i"a""#);
    assert_free(r#""a""#, r#"i"A""#);
    assert_free(r#""A""#, r#"i"a""#);
    assert_free(r#""a"*"#, r#"i"a"*"#);
    assert_free(r#""Ab"*"#, r#"i"aB"*"#);
    assert_costs(r#"i"a""#, r#""a""#);
    assert_costs(r#"i"A""#, r#""a""#);
    assert_costs(r#"i"a"*"#, r#""a"*"#);
    assert_costs(r#"i"a"*"#, r#""A"*"#);
}

#[test]
fn a_folded_atom_over_another_folded_one_compares_under_the_fold() {
    assert_free(r#"i"a""#, r#"i"A""#);
    assert_free(r#"i"A""#, r#"i"a""#);
    assert_free(r#"i"ab""#, r#"i"A"*"#);
    assert_free(r#"i"AB"*"#, r#"i"a"*"#);
    assert_costs(r#"i"a"*"#, r#"i"AB"*"#);
    assert_costs(r#"i"a"*"#, r#"i"a""#);
    assert_costs(r#"i"a""#, r#"i"b""#);
}

#[test]
fn the_fold_is_ascii_only_in_the_ratchet_too() {
    assert_costs(r#""é""#, r#"i"É""#);
    assert_costs(r#""É""#, r#"i"é""#);
    assert_free(r#""é""#, r#"i"é""#);
    assert_free(r#""éa""#, r#"i"éA""#);
    assert_free(r#""éa""#, r#"i"é"*"#);
    assert_costs(r#""éa""#, r#"i"É"*"#);
}

#[test]
fn a_different_value_a_different_kind_of_element_or_a_vanished_atom_costs_a_knob() {
    assert_costs(r#""a""#, r#""b""#);
    assert_costs(r#""a""#, "a");
    assert_costs("a", r#""a""#);
    assert_costs(r#""a""#, "(");
    assert_costs("(", r#""a""#);
    assert_costs(r#""a" | b"#, r#""a""#);
    assert_costs(r#""a" | b"#, "b");
}

/// Атом внутри окна: новый вариант — непрерывная часть прежнего, где каждый элемент нового ловит не
/// меньше элемента прежнего.
#[test]
fn a_window_of_the_old_variant_is_covered_element_by_element() {
    assert_free(r#"f ( "ab" )"#, r#"( "a"*"#);
    assert_free(r#"f ( "ab" )"#, r#""a"* )"#);
    assert_free(r#"f ( "ab" )"#, r#"f ( "a"* )"#);
    assert_free(r#"f ( "ab" , x )"#, r#""a"* , x"#);
    assert_free(r#"f ( "ab" )"#, r#"( i"AB" )"#);
    assert_free(r#"f ( "ab" )"#, r#""ab""#);
    assert_costs(r#"( "a"*"#, r#"f ( "ab" )"#);
    assert_costs(r#"f ( "a"* )"#, r#"( "ab" )"#);
    assert_costs(r#"f ( i"a" )"#, r#"( "a" )"#);
    assert_costs(r#"f ( "a" )"#, r#"f ( "b" )"#);
    assert_costs(r#"f ( "ab" , x )"#, r#"( "a"* , y"#);
}

/// Подробность называет непокрытые прежние варианты, как у слов.
#[test]
fn an_uncovered_old_alternative_with_an_atom_is_named() {
    let detail = assert_costs(r#""a" | "b""#, r#""a"*"#);
    assert!(
        detail.ends_with(r#"; not caught by the new pattern: `"b"`"#),
        "{detail}"
    );
    let detail = assert_costs(r#""a"* | f"#, r#""a" | f"#);
    assert!(
        detail.contains(r#"not caught by the new pattern: `"a"*`"#),
        "{detail}"
    );
    assert_free(r#""a" | "b""#, r#""a"* | "b"*"#);
    assert_free(r#""a" | "b""#, r#"i"a" | "b"*"#);
}

#[test]
fn an_added_variant_that_contains_an_old_one_with_atoms_can_take_its_position() {
    for (old, new, taker, taken) in [
        (r#""a"*"#, r#""a"* | "ab" c"#, r#""ab" c"#, r#""a"*"#),
        (r#""ab""#, r#""ab" | "a"* x"#, r#""a"* x"#, r#""ab""#),
        (r#""a""#, r#""a" | i"A" x"#, r#"i"A" x"#, r#""a""#),
        (r#"i"a""#, r#"i"a" | "A" x"#, r#""A" x"#, r#"i"a""#),
        (r#""ab""#, r#""ab" | y "a"* x"#, r#"y "a"* x"#, r#""ab""#),
    ] {
        let detail = assert_costs(old, new);
        let want = format!(
            "alternative `{}` can take the position of `{}`",
            shown(taker),
            shown(taken)
        );
        assert!(detail.contains(&want), "`{old}` -> `{new}`: {detail}");
    }
}

#[test]
fn an_added_variant_that_overlaps_an_old_one_by_its_end_and_start_takes_its_position() {
    for (old, new, taker, taken) in [
        (r#""ab" y"#, r#""ab" y | z "a"*"#, r#"z "a"*"#, r#""ab" y"#),
        (r#""ab" y"#, r#""ab" y | y "a"*"#, r#"y "a"*"#, r#""ab" y"#),
        (r#"y "ab""#, r#"y "ab" | "a"* z"#, r#""a"* z"#, r#"y "ab""#),
        (r#"x "a"*"#, r#"x "a"* | "ab" y"#, r#""ab" y"#, r#"x "a"*"#),
        (r#"x i"a""#, r#"x i"a" | "A" y"#, r#""A" y"#, r#"x i"a""#),
    ] {
        let detail = assert_costs(old, new);
        let want = format!(
            "alternative `{}` can take the position of `{}`",
            shown(taker),
            shown(taken)
        );
        assert!(detail.contains(&want), "`{old}` -> `{new}`: {detail}");
    }
}

/// Добавленный вариант, чьи атомы не могут совпасть с атомами прежнего на одном литерале, ничего не
/// забирает: бесплатно.
#[test]
fn an_added_variant_whose_atoms_can_never_meet_the_old_ones_costs_nothing() {
    assert_free(r#""ab""#, r#""ab" | "c" x"#);
    assert_free(r#""ab" y"#, r#""ab" y | z "c"*"#);
    assert_free(r#""a""#, r#""a" | "b" x"#);
    assert_free(r#""ab""#, r#""ab" | "b"* x"#);
    assert_free(r#"x "ab""#, r#"x "ab" | "b"* y"#);
    assert_free(r#""a" y"#, r#""a" y | z "b"*"#);
    // Точный атом длиннее начала прежнего не пересекается с ним и в «могут совпасть» не попадает.
    assert_free(r#""a""#, r#""a" | "ab" x"#);
    assert_free(r#""abc"*"#, r#""abc"* | "ab" x"#);
    // Регистр: `"B"` без свёртки не совпадёт с `"b"`.
    assert_free(r#""b" y"#, r#""b" y | z "B"*"#);
}

/// Прежние формы не изменились: слова и знаки, перестановка, добавленный независимый вариант.
#[test]
fn the_old_forms_cost_what_they_cost_before() {
    assert_free("a b", "a");
    assert_free("a | b", "b | a");
    assert_free(".unwrap(", ".unwrap( | .expect(");
    assert_costs("a", "b");
    assert_costs("a b", "a b c");
}

#[test]
fn the_measures_with_a_pattern_carry_the_knob_and_a_loosening_names_the_pair() {
    let forbidden = |pattern: &str, production_only: bool| MeasureBuf::ForbiddenPattern {
        pattern: pattern.to_owned(),
        scope: vec!["src/**".to_owned()],
        production_only,
    };
    let tight = forbidden(r#""ANGARABASE_"*"#, false);
    let loose = forbidden(r#""ANGARABASE_X""#, false);
    assert!(tight
        .loosened_by(&forbidden(r#""ANGARA"*"#, false))
        .is_empty());
    let knobs = tight.loosened_by(&loose);
    assert_eq!(knobs.len(), 1, "{knobs:?}");
    assert_eq!(knobs[0].knob, "pattern changed");
    assert!(
        knobs[0]
            .detail
            .starts_with(r#"`"ANGARABASE_"*` -> `"ANGARABASE_X"`"#),
        "{}",
        knobs[0].detail
    );
    // Вместе с флагом: обе ручки, как раньше.
    let both = tight.loosened_by(&forbidden(r#""ANGARABASE_X""#, true));
    assert_eq!(both.len(), 2, "{both:?}");

    let marker = |pattern: &str| MeasureBuf::MarkerNear {
        pattern: pattern.to_owned(),
        marker: "ENV:".to_owned(),
        window: 1,
        scope: vec!["src/**".to_owned()],
        production_only: true,
    };
    assert!(marker(r#""A""#).loosened_by(&marker(r#"i"a"*"#)).is_empty());
    assert_eq!(marker(r#"i"a"*"#).loosened_by(&marker(r#""A""#)).len(), 1);

    let inventory = |pattern: &str| MeasureBuf::PatternInventory {
        pattern: pattern.to_owned(),
        scope: vec!["src/**".to_owned()],
        production_only: true,
        mode: "exact".to_owned(),
    };
    assert!(inventory(r#""A""#)
        .loosened_by(&inventory(r#""A"*"#))
        .is_empty());
    assert_eq!(
        inventory(r#""A"*"#).loosened_by(&inventory(r#""A""#)).len(),
        1
    );
}

/// Шаблон, который не разобрать, строже не считается, и с атомом тоже.
#[test]
fn a_pattern_that_does_not_parse_is_never_stricter() {
    let knob = pattern_knob(r#""a""#, r#""a\q""#).expect("a bad atom costs a knob");
    assert_eq!(knob.knob, "pattern changed");
    assert!(pattern_knob(r#""a\q""#, r#""a""#).is_some());
}
