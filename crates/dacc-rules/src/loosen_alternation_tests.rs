//! Храповик и альтернативы шаблона (решение 70): новый шаблон не мягче прежнего, только если для
//! каждого прежнего варианта есть новый вариант — его непрерывная часть, и ни один вариант нового
//! шаблона не может забрать вхождение у варианта прежнего. Пара «вариант нового, вариант прежнего»
//! стоит ручки `pattern changed`, если первый содержит второй строго либо конец одного равен началу
//! другого при длине, меньшей обоих, и не верно, что оба варианта есть и в прежнем, и в новом
//! шаблоне. Свободны добавленный вариант без таких пар, перестановка и обычное сужение; снятый
//! вариант, не покрытый другим, — ручка, и сообщение называет его, а пару называет тоже. Правило
//! одно для `ForbiddenPattern`, `MarkerNear` и `PatternInventory`, у шаблонов из одного варианта
//! исключения нет. Перебор, что подтверждает границу на случайных парах, — в
//! `pattern_ratchet_property_tests.rs`.

use crate::MeasureBuf;

/// Текст значения в проекции: `\` в шаблоне удваивается.
fn escaped(pattern: &str) -> String {
    pattern.replace('\\', "\\\\")
}

fn forbidden(pattern: &str) -> MeasureBuf {
    build(
        "forbidden-pattern",
        &format!(
            "pattern={},scope=src/**,production_only=true",
            escaped(pattern)
        ),
    )
}

fn marker(pattern: &str) -> MeasureBuf {
    build(
        "marker-near",
        &format!(
            "pattern={},marker=SAFETY:,window=2,scope=src/**,production_only=true",
            escaped(pattern)
        ),
    )
}

fn inventory_in(pattern: &str, mode: &str) -> MeasureBuf {
    build(
        "pattern-inventory",
        &format!(
            "pattern={},scope=src/**,production_only=true,mode={mode}",
            escaped(pattern)
        ),
    )
}

fn inventory(pattern: &str) -> MeasureBuf {
    inventory_in(pattern, "exact")
}

fn build(kind: &str, params: &str) -> MeasureBuf {
    MeasureBuf::parse(kind, params).unwrap_or_else(|e| panic!("{kind} {params}: {e}"))
}

/// Мера с шаблоном `pattern` и прочими параметрами по умолчанию.
type Make = fn(&str) -> MeasureBuf;

/// Три меры с шаблоном: одно правило сравнения на всех.
const MEASURES: [(&str, Make); 3] = [
    ("forbidden-pattern", forbidden),
    ("marker-near", marker),
    ("pattern-inventory", inventory),
];

/// Названные ручки как пары «ручка: подробность».
fn knobs(old: &MeasureBuf, new: &MeasureBuf) -> Vec<String> {
    old.loosened_by(new)
        .into_iter()
        .map(|l| format!("{}: {}", l.knob, l.detail))
        .collect()
}

/// Смена шаблона `old` на `new` ничего не ослабляет ни в одной из трёх мер.
fn assert_free(old: &str, new: &str) {
    for (kind, make) in MEASURES {
        let found = knobs(&make(old), &make(new));
        assert!(found.is_empty(), "{kind}: `{old}` -> `{new}`: {found:?}");
    }
}

/// Смена шаблона `old` на `new` ослабляет ровно одной ручкой `pattern changed`, и подробность
/// называет каждый непокрытый прежний вариант, а покрытые — нет. Названия пар «вариант нового забирает
/// позицию» идут за перечнем непокрытых и здесь не сверяются.
fn assert_loosens(old: &str, new: &str, uncovered: &[&str], covered: &[&str]) {
    for (kind, make) in MEASURES {
        let found = knobs(&make(old), &make(new));
        assert_eq!(found.len(), 1, "{kind}: `{old}` -> `{new}`: {found:?}");
        assert!(
            found[0].starts_with("pattern changed: "),
            "{kind}: {found:?}"
        );
        let tail = found[0]
            .split_once("not caught by the new pattern: ")
            .map_or_else(
                || panic!("{kind}: no uncovered variant named: {found:?}"),
                |(_, tail)| tail,
            );
        let tail = tail.split("; alternative `").next().unwrap_or(tail);
        let named: Vec<&str> = tail.split(", ").collect();
        let want: Vec<String> = uncovered.iter().map(|v| format!("`{v}`")).collect();
        assert_eq!(named, want, "{kind}: `{old}` -> `{new}`");
        for part in covered {
            assert!(
                !tail.contains(&format!("`{part}`")),
                "{kind}: {part} is covered: {found:?}"
            );
        }
    }
}

/// Смена шаблона `old` на `new` ослабляет ровно одной ручкой `pattern changed`, и подробность
/// называет пару: вариант нового шаблона `taker` может забрать позицию у варианта прежнего `taken`.
/// Все пары из `pairs` названы, других нет.
fn assert_takes_over(old: &str, new: &str, pairs: &[(&str, &str)]) {
    for (kind, make) in MEASURES {
        let found = knobs(&make(old), &make(new));
        assert_eq!(found.len(), 1, "{kind}: `{old}` -> `{new}`: {found:?}");
        assert!(
            found[0].starts_with("pattern changed: "),
            "{kind}: {found:?}"
        );
        let named = found[0].matches("can take the position of").count();
        assert_eq!(named, pairs.len(), "{kind}: `{old}` -> `{new}`: {found:?}");
        for (taker, taken) in pairs {
            let want = format!("alternative `{taker}` can take the position of `{taken}`");
            assert!(found[0].contains(&want), "{kind}: no {want:?} in {found:?}");
        }
    }
}

// --- без ручки ---

#[test]
fn an_added_alternative_and_a_permutation_cost_nothing() {
    assert_free("a", "a | b");
    assert_free("a b", "a b | c");
    assert_free("a | b", "a | b | c");
    assert_free("a | b", "b | a");
    assert_free("a | b | c d", "c d | a | b");
    assert_free("a|b", "a | b");
    assert_free(
        "std::env::var | std::env::vars",
        "std::env::vars | std::env::var",
    );
}

#[test]
fn every_old_alternative_covered_by_a_contiguous_part_costs_nothing() {
    assert_free("a b | c d", "b | d");
    assert_free("a b | c", "b | c");
    assert_free("std::env::var | Rc", "env::var | Rc");
    assert_free("std::env::var | Rc", "var | Rc");
    // Каждый новый вариант — часть какого-то прежнего, и каждый прежний покрыт.
    assert_free("a b c | d e f", "b | e | a b");
}

#[test]
fn an_alternative_covered_by_another_new_alternative_may_be_dropped() {
    // `a` — часть и `a`, и `a b`: оба прежних варианта покрыты одним новым.
    assert_free("a | a b", "a");
    assert_free("a | a b | c", "a | c");
    assert_free("a b | b c", "b");
}

#[test]
fn the_code_pipe_is_a_token_of_a_variant_like_any_other() {
    assert_free("a \\|\\| b", "a | b");
    assert_free("\\|x\\|", "x");
    assert_free("a \\|\\| b | c", "\\|\\| | c");
}

// --- ручка pattern changed: непокрытый прежний вариант назван ---

#[test]
fn a_dropped_alternative_that_nothing_covers_is_a_loosening_and_is_named() {
    assert_loosens("a | b", "a", &["b"], &["a"]);
    assert_loosens("a | b", "b", &["a"], &["b"]);
    assert_loosens("a | b | c", "a", &["b", "c"], &["a"]);
    assert_loosens("a b | c d", "b", &["c d"], &["a b"]);
    assert_loosens("a | b", "a | c", &["b"], &["a"]);
    assert_loosens(
        "std::env::var | std::env::vars",
        "std::env::var",
        &["std::env::vars"],
        &["std::env::var"],
    );
}

#[test]
fn a_new_alternative_that_is_not_a_part_of_the_old_one_does_not_cover_it() {
    // `b c` длиннее `b`: ловит меньше, значит, `b` не покрыт.
    assert_loosens("a | b", "b c | a", &["b"], &["a"]);
    // Каждый прежний вариант сузили.
    assert_loosens("a | b", "a c | b c", &["a", "b"], &[]);
}

#[test]
fn a_code_pipe_in_place_of_a_separator_loosens_naming_the_old_alternatives() {
    assert_loosens("a | b", "a \\|\\| b", &["a", "b"], &[]);
    assert_loosens("a | b", "a \\| b", &["a", "b"], &[]);
}

#[test]
fn the_message_shows_both_patterns_canonically_and_the_uncovered_alternatives() {
    for (kind, make) in MEASURES {
        assert_eq!(
            knobs(&make("a  |b|  c"), &make("a")),
            ["pattern changed: `a | b | c` -> `a`; not caught by the new pattern: `b`, `c`"],
            "{kind}"
        );
        assert_eq!(
            knobs(&make("a \\|\\| b | c"), &make("c d | a")),
            ["pattern changed: `a\\|\\|b | c` -> `c d | a`; not caught by the new pattern: `c`; alternative `c d` can take the position of `c`"],
            "{kind}"
        );
    }
}

/// Прежний шаблон без `|` называет себя целиком: непокрытый вариант и есть он, повторять нечего.
#[test]
fn a_single_variant_pattern_keeps_its_message() {
    for (kind, make) in MEASURES {
        assert_eq!(
            knobs(&make("std::env::var"), &make("std::env::var_os")),
            ["pattern changed: `std::env::var` -> `std::env::var_os`"],
            "{kind}"
        );
        assert_eq!(
            knobs(&make("a b"), &make("c | d")),
            ["pattern changed: `a b` -> `c | d`"],
            "{kind}"
        );
        assert_eq!(
            knobs(&make("a b"), &make("c d | e f")),
            ["pattern changed: `a b` -> `c d | e f`"],
            "{kind}"
        );
    }
}

/// Шаблон `a || b` разбору не поддаётся (правило собрано руками, а не разбором проекции); сравнение
/// с ним, как бы ни был записан другой шаблон, строже не считается.
#[test]
fn a_pattern_that_does_not_parse_is_never_stricter() {
    let raw = |pattern: &str| MeasureBuf::ForbiddenPattern {
        pattern: pattern.to_owned(),
        scope: vec!["src/**".to_owned()],
        production_only: true,
    };
    assert_eq!(
        knobs(&raw("a || b"), &raw("a \\|\\| b")),
        ["pattern changed: `a || b` -> `a\\|\\|b`"]
    );
    assert_eq!(
        knobs(&raw("a b"), &raw("a || b")),
        ["pattern changed: `a b` -> `a || b`"]
    );
}

// --- добавленный вариант может забрать позицию у прежнего ---

/// В позиции побеждает самый длинный вариант, и вхождения не перекрываются: добавленный вариант,
/// что содержит прежний или перекрывается с ним концом и началом, забирает у него вхождение.
#[test]
fn an_added_alternative_that_contains_an_old_one_is_a_loosening_naming_the_pair() {
    assert_takes_over(
        "unsafe {",
        "unsafe { | ; unsafe {",
        &[(";unsafe{", "unsafe{")],
    );
    assert_takes_over("a", "a | a a", &[("a a", "a")]);
    assert_takes_over("a | b", "a | b | x a y", &[("x a y", "a")]);
    // Прежний вариант остался и в позиции проигрывает длинному.
    assert_takes_over(
        "std::env::var",
        "std::env::var | a::std::env::var",
        &[("a::std::env::var", "std::env::var")],
    );
}

#[test]
fn an_added_alternative_whose_end_is_the_start_of_an_old_one_is_a_loosening() {
    // Конец прежнего `a b` равен началу добавленного `b c`: на `a b c` длинному вариантом ничего
    // не остаётся, побеждает `a b`, и вхождение `b c` пропало бы.
    assert_takes_over("a b", "a b | b c", &[("b c", "a b")]);
    assert_takes_over("a b c", "a b c | c d", &[("c d", "a b c")]);
    assert_takes_over("a b c", "a b c | b c d", &[("b c d", "a b c")]);
}

#[test]
fn an_added_alternative_whose_start_is_the_end_of_an_old_one_is_a_loosening() {
    // Конец добавленного `z a` равен началу прежнего `a b`: на `z a b` добавленный забирает `a`.
    assert_takes_over("a b", "a b | z a", &[("z a", "a b")]);
    assert_takes_over("a b c", "a b c | y a b", &[("y a b", "a b c")]);
}

#[test]
fn a_short_added_alternative_that_overlaps_the_long_old_one_it_is_part_of_is_a_loosening() {
    // `a a` — часть `a a b`, но на `a a a b` он забирает позицию `a a b`: конец `a` равен началу `a`.
    assert_takes_over("a a b", "a a b | a a", &[("a a", "a a b")]);
    assert_takes_over("a b a", "a b a | b a", &[("b a", "a b a")]);
}

#[test]
fn an_added_alternative_without_containing_or_overlapping_costs_nothing() {
    assert_free(".unwrap(", ".unwrap( | .expect(");
    // Часть прежнего, концы не пересекаются: на любом тексте прежний побеждает на своей позиции.
    assert_free("a b", "a b | a");
    assert_free("a b", "a b | b");
    assert_free("a b c", "a b c | b");
    assert_free("std::env::var", "std::env::var | env::var");
    assert_free("unsafe {", "unsafe { | unsafe fn | unsafe impl");
    // Добавленный `a` — конец прежнего `x a` целиком: это его часть, а не перекрытие.
    assert_free("x a", "x a | a");
}

#[test]
fn variants_kept_on_both_sides_are_not_compared_with_each_other() {
    // Варианты `a b` и `b c` перекрываются между собой; они есть и в прежнем, и в новом шаблоне, их
    // взаимное положение не менялось, и храповик с этой парой ничего не делает.
    assert_free("a b | b c", "b c | a b");
    assert_free("a b | b c", "a b | b c | x");
    // Новый вариант, что перекрывается с прежним, — ручка, а пара прежних при нём — нет.
    assert_takes_over("a b | b c", "a b | b c | c d", &[("c d", "b c")]);
}

/// Вариант, что остался, может забрать позицию у снятого: добавленного варианта тут нет.
#[test]
fn a_variant_that_stays_can_take_the_position_of_a_dropped_one() {
    assert_takes_over("c c | a c", "c | c c", &[("c c", "a c")]);
    assert_takes_over("a c | c a c", "c a c | c", &[("c a c", "a c")]);
}

/// Шаблон из одного варианта исключения не имеет: сужение, что перекрывается с прежним концом и
/// началом, стоит ручки, как любая другая пара.
#[test]
fn a_narrowing_that_overlaps_the_old_pattern_costs_a_knob() {
    assert_takes_over("a b a", "b a", &[("b a", "a b a")]);
    assert_takes_over("a a b", "a a", &[("a a", "a a b")]);
    assert_takes_over("\\|x\\|", "\\|x", &[("\\|x", "\\|x\\|")]);
}

/// Обычные сужения шаблона из одного варианта свободны: часть прежнего без перекрытия концами.
#[test]
fn ordinary_narrowings_of_a_single_pattern_stay_free() {
    assert_free(".unwrap()", ".unwrap(");
    assert_free("std::env::var", "env::var");
    assert_free("std::env::var", "std::env");
    assert_free("unsafe {", "unsafe");
    assert_free("unsafe {", "{");
    assert_free("Rc<RefCell", "RefCell");
}

/// Правило одно для трёх мер, и цена перестановки или нового неконфликтного модуля — ноль.
#[test]
fn a_new_alternative_far_from_the_old_ones_and_a_reordering_cost_nothing() {
    assert_free("a | b | c", "c | b | a");
    assert_free("a::b:: | c::d::", "c::d:: | a::b:: | e::f::");
}

// --- особые ветки мер ---

#[test]
fn the_pattern_knob_goes_first_and_the_mode_knob_follows_in_a_pattern_inventory() {
    let old = inventory_in("a | b", "exact");
    let new = inventory_in("a", "ratchet-down");
    let found = knobs(&old, &new);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].starts_with("pattern changed: "), "{found:?}");
    assert!(found[0].contains("`b`"), "{found:?}");
    assert!(found[1].starts_with("mode relaxed: "), "{found:?}");
    // Режим сам по себе при том же шаблоне: только режим.
    assert_eq!(
        knobs(
            &inventory_in("a | b", "exact"),
            &inventory_in("b | a", "ratchet-down")
        ),
        ["mode relaxed: `exact` -> `ratchet-down`"]
    );
}

#[test]
fn the_pattern_knob_of_a_marker_goes_before_the_marker_and_window_knobs() {
    let old = build(
        "marker-near",
        "pattern=unsafe { | unsafe fn,marker=SAFETY:,window=1,scope=src/**,production_only=false",
    );
    let new = build(
        "marker-near",
        "pattern=unsafe {,marker=SAFE:,window=3,scope=src/**,production_only=false",
    );
    let found = knobs(&old, &new);
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(found[0].starts_with("pattern changed: "), "{found:?}");
    assert!(found[0].contains("`unsafe fn`"), "{found:?}");
    assert!(found[1].starts_with("marker changed: "), "{found:?}");
    assert!(found[2].starts_with("window widened: "), "{found:?}");
}

#[test]
fn an_attribute_is_compared_as_before_and_an_unparsable_one_is_a_change() {
    let attr = |text: &str| build("required-attr", &format!("attr={}", escaped(text)));
    assert!(knobs(&attr("#![deny(a)]"), &attr("#![ deny ( a ) ]")).is_empty());
    assert_eq!(
        knobs(&attr("#![deny(a)]"), &attr("#![forbid(a)]")),
        ["attr changed: `#![deny(a)]` -> `#![forbid(a)]`"]
    );
}
