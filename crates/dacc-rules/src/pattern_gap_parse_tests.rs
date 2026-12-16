//! Разбор и вид ограниченного разрыва `..N` (решение 70, работа w-pattern-gap): запись вплотную, отказы
//! с названной причиной, место разрыва в варианте, лимит четырёх разрывов, канонический текст и круг
//! «разбор показанного равен».

use crate::pattern::Pattern;

fn pattern(text: &str) -> Pattern {
    Pattern::parse(text).unwrap_or_else(|e| panic!("{text:?}: {e}"))
}

fn refusal(text: &str) -> String {
    Pattern::parse(text).expect_err(&format!("{text:?} must be refused"))
}

fn assert_refused(text: &str, reason: &str) {
    let error = refusal(text);
    assert!(
        error.contains(reason),
        "{text:?}: no {reason:?} in: {error}"
    );
}

// --- запись ---

#[test]
fn a_gap_is_two_dots_and_a_decimal_number_written_together() {
    for (text, shown) in [
        ("a ..3 b", "a ..3 b"),
        ("a ..1 b", "a ..1 b"),
        ("a ..64 b", "a ..64 b"),
        ("a ..10 b", "a ..10 b"),
        // Пробелы вокруг разрыва значат не больше, чем между любыми двумя токенами.
        ("a..3 b", "a ..3 b"),
        ("  a\n..8\tb ", "a ..8 b"),
        (".unwrap( ..5 )", ".unwrap( ..5 )"),
        ("a ..2 b c ..3 d", "a ..2 b c ..3 d"),
        ("a ..3 b | c ..4 d | e", "a ..3 b | c ..4 d | e"),
    ] {
        assert_eq!(pattern(text).display(), shown, "{text:?}");
    }
}

/// Разрыв — число вплотную к двум точкам; без числа это прежние знаки кода.
#[test]
fn two_dots_without_a_number_are_still_the_code_signs() {
    for (text, shown) in [
        ("a .. b", "a..b"),
        ("a ..= b", "a..=b"),
        ("a ... b", "a...b"),
        ("..", ".."),
        ("a .. ..3 b", "a.. ..3 b"),
        ("a ..3 ..", "a ..3 .."),
    ] {
        assert_eq!(pattern(text).display(), shown, "{text:?}");
    }
}

// --- отказы записи ---

#[test]
fn a_number_that_is_not_a_plain_decimal_one_to_sixty_four_is_refused_with_the_reason() {
    for text in [
        "a ..0x8 b",
        "a ..8u8 b",
        "a ..8.5 b",
        "a ..1_0 b",
        "a ..8e1 b",
        "a ..0b1 b",
        "a ..8abc b",
    ] {
        assert_refused(text, "plain decimal");
    }
    for text in ["a ..08 b", "a ..008 b", "a ..00 b"] {
        assert_refused(text, "leading zero");
    }
    for text in [
        "a ..0 b",
        "a ..65 b",
        "a ..100 b",
        "a ..99999999999999999999999 b",
    ] {
        assert_refused(text, "out of range");
    }
}

#[test]
fn the_refusal_of_a_gap_number_names_the_whole_range_and_an_example() {
    let error = refusal("a ..65 b");
    assert!(error.contains("1 to 64"), "{error}");
    assert!(error.contains("..8"), "{error}");
}

#[test]
fn three_dots_before_a_number_are_refused_and_so_are_more() {
    assert_refused("a ...8 b", "exactly two dots");
    assert_refused("a ....8 b", "exactly two dots");
    assert_refused("...8", "exactly two dots");
}

/// Без смежности число — литерал, как и было; сообщение подсказывает запись.
#[test]
fn a_number_apart_from_the_dots_is_a_literal_refusal_that_shows_the_spelling() {
    for text in ["a .. 8 b", "a . . 8 b", "a ..\n8 b", "a . .8 b", "a .8 b"] {
        assert_refused(text, "literal");
    }
    for text in ["a .. 8 b", "a . . 8 b"] {
        assert_refused(text, "written `..N`");
    }
    // Число без двух точек перед ним — прежний отказ, подсказки о разрыве в нём нет.
    for text in ["a 8 b", "a .8 b"] {
        assert!(!refusal(text).contains("..N"), "{text:?}");
    }
}

// --- место в варианте ---

#[test]
fn a_gap_at_the_start_or_the_end_of_an_alternative_is_refused() {
    assert_refused("..3 a", "start of an alternative");
    assert_refused("a ..3", "end of an alternative");
    assert_refused("..3", "start of an alternative");
    assert_refused("a | ..3 b", "start of an alternative");
    assert_refused("a ..3 | b", "end of an alternative");
    assert_refused("a ..3 b | ..4 c", "start of an alternative");
    assert_refused("a ..3 b | c ..4", "end of an alternative");
}

#[test]
fn a_refusal_of_one_alternative_among_several_names_its_number() {
    let error = refusal("a | b ..3");
    assert!(error.contains("number 2 of 2"), "{error}");
    // У единственного варианта номера нет.
    assert!(!refusal("a ..3").contains("number"));
}

#[test]
fn two_gaps_in_a_row_are_refused() {
    assert_refused("a ..2 ..3 b", "two gaps in a row");
    assert_refused("a ..2..3 b", "two gaps in a row");
    assert_refused("a ..2 b ..3 ..4 c", "two gaps in a row");
}

#[test]
fn at_most_four_gaps_in_one_alternative_and_the_fifth_is_refused() {
    let four = "a ..1 b ..2 c ..3 d ..4 e";
    assert_eq!(pattern(four).display(), four);
    assert_refused("a ..1 b ..2 c ..3 d ..4 e ..5 f", "at most 4");
    assert_refused("a ..1 b ..1 c ..1 d ..1 e ..1 f ..1 g", "at most 4");
    // Лимит на вариант, а не на шаблон: два варианта по четыре разрыва — можно.
    let two = format!("{four} | f ..1 g ..2 h ..3 i ..4 j");
    assert_eq!(pattern(&two).variants().len(), 2);
}

/// Атрибут `RequiredAttr` разрыва не берёт: число в нём отказ, как и было.
#[test]
fn a_required_attribute_takes_no_gap() {
    for text in ["#![cfg(a ..3 b)]", "#![cfg(..3)]"] {
        let error = crate::attr::parse(text).expect_err(text);
        assert!(error.contains("literal"), "{text:?}: {error}");
    }
    // Знаки `..` без числа в атрибуте допустимы.
    crate::attr::parse("#![cfg(a .. b)]").unwrap();
}

// --- канонический вид ---

/// Разрыв показан через пробелы и разбирается обратно в равный шаблон: рядом со словами, знаками,
/// атомами, с точками, решётками и экранированной чертой.
#[test]
fn display_round_trips_to_an_equal_pattern_next_to_every_kind_of_element() {
    for text in [
        "a ..3 b",
        "a ..3 b ..1 c",
        r#""a"* ..3 b"#,
        r#"a ..3 "b"*"#,
        r#"i"A" ..1 i"b"*"#,
        r#""a" ..2 "b""#,
        r#"x ..2 "a"* ..3 y"#,
        "( ..4 )",
        ". ..3 .",
        ".. ..3 ..",
        "... ..3 ...",
        "\\| ..2 \\|",
        "# ..3 !",
        "r ..2 #",
        "r ..2 '",
        "' ..2 '",
        "/ ..3 /",
        "/ ..3 *",
        "* ..2 \"a\"",
        "a ..3 b | c ..4 d",
        "a \\|\\| ..3 b",
    ] {
        let parsed = pattern(text);
        let shown = parsed.display();
        let again = Pattern::parse(&shown).unwrap_or_else(|e| panic!("{shown:?}: {e}"));
        assert_eq!(again, parsed, "{text:?} shown as {shown:?}");
        assert_eq!(again.display(), shown, "{text:?}");
    }
}

#[test]
fn a_gap_is_shown_with_a_space_on_both_sides_even_when_written_without() {
    assert_eq!(pattern("a..3\"b\"").display(), "a ..3 \"b\"");
    assert_eq!(pattern("\"a\"*..3 b").display(), "\"a\"* ..3 b");
    assert_eq!(pattern("(..3)").display(), "( ..3 )");
}

/// Круг на переборе коротких вариантов: слова, знаки, атомы и разрывы в любых допустимых местах.
/// Показ разобранного шаблона `first g1 second g2 third` читается обратно в равный шаблон. `None` —
/// последовательность не проверяется (не шаблон или слитные `'`), иначе: есть ли в показе разрыв.
fn round_trip([first, second, third]: [&str; 3], (g1, g2): (&str, &str)) -> Option<bool> {
    // Три `'` подряд показаны слитно и читаются как символ: прежняя граница показа
    // (`needs_space`), к разрыву она не относится.
    if [first, second, third] == ["'"; 3] && g1.is_empty() && g2.is_empty() {
        return None;
    }
    let text = format!("{first} {g1} {second} {g2} {third}");
    let parsed = Pattern::parse(&text).ok()?;
    let shown = parsed.display();
    let again =
        Pattern::parse(&shown).unwrap_or_else(|e| panic!("{text:?} shown as {shown:?}: {e}"));
    assert_eq!(again, parsed, "{text:?} shown as {shown:?}");
    Some(shown.contains("..1") || shown.contains("..64"))
}

#[test]
fn display_round_trips_on_every_short_sequence_with_gaps() {
    let elements = &[
        "a", "b", "(", ".", "#", "*", "\\|", "r", "'", r#""a""#, r#""a"*"#, r#"i"A""#,
    ];
    let gaps = ["..1", "..64"];
    let (mut checked, mut gapped) = (0, 0);
    let sequences = elements.iter().flat_map(|&first| {
        elements
            .iter()
            .flat_map(move |&second| elements.iter().map(move |&third| [first, second, third]))
    });
    for sequence in sequences {
        for gap_pair in [("", ""), (gaps[0], ""), ("", gaps[1]), (gaps[1], gaps[0])] {
            if let Some(shown_gap) = round_trip(sequence, gap_pair) {
                checked += 1;
                gapped += usize::from(shown_gap);
            }
        }
    }
    assert!(checked > 4_000 && gapped > 3_000, "{checked} {gapped}");
}
