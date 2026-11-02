//! Тесты альтернатив шаблона лексем (решение 70): `|` разделяет варианты, `\|` — знак кода; отказы
//! с названной причиной; самый длинный вариант в позиции без перекрытий; независимость от порядка
//! вариантов; `production_only`; канонический текст и круг «текст — шаблон — текст».

use crate::pattern::Pattern;
use crate::scan::parse_file;
use crate::MeasureBuf;

fn pattern(text: &str) -> Pattern {
    Pattern::parse(text).unwrap_or_else(|e| panic!("{text:?}: {e}"))
}

/// Строки вхождений шаблона в текст; `production_only` пропускает тестовый код.
fn lines(pattern_text: &str, source: &str, production_only: bool) -> Vec<usize> {
    let parsed = parse_file(source).expect("source lexes");
    pattern(pattern_text).occurrences(&parsed, production_only)
}

/// Первая и последняя строки каждого вхождения.
fn spans(pattern_text: &str, source: &str, production_only: bool) -> Vec<(usize, usize)> {
    let parsed = parse_file(source).expect("source lexes");
    pattern(pattern_text).spans(&parsed, production_only)
}

/// Все перестановки списка.
fn permutations<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut out = Vec::new();
    for at in 0..items.len() {
        let mut rest = items.to_vec();
        let head = rest.remove(at);
        for mut tail in permutations(&rest) {
            tail.insert(0, head.clone());
            out.push(tail);
        }
    }
    out
}

// --- разбор и канонический текст ---

#[test]
fn a_bare_pipe_separates_alternatives_and_display_joins_them_canonically() {
    for (text, shown) in [
        ("a | b", "a | b"),
        ("a|b", "a | b"),
        ("  a\n|\tb  ", "a | b"),
        ("a | b | c", "a | b | c"),
        (
            "std::env::var|std :: env :: vars",
            "std::env::var | std::env::vars",
        ),
        ("unsafe   fn | unsafe {", "unsafe fn | unsafe{"),
    ] {
        assert_eq!(pattern(text).display(), shown, "{text:?}");
    }
}

/// Групп нет, поэтому `|` разделяет варианты и внутри скобок: шаблоны без парных скобок допустимы.
#[test]
fn a_pipe_inside_brackets_still_separates_and_open_brackets_are_allowed() {
    assert_eq!(
        pattern(".unwrap( | .expect(").display(),
        ".unwrap( | .expect("
    );
    assert_eq!(pattern("f( | g(x | h)").display(), "f( | g(x | h)");
    let source = "fn f() {\n    a.unwrap();\n    b.expect(\"m\");\n    c.unwrap_or(1);\n}\n";
    assert_eq!(lines(".unwrap( | .expect(", source, false), [2, 3]);
}

#[test]
fn a_backslash_pipe_is_the_code_sign_and_matches_only_the_code_sign() {
    assert_eq!(pattern("a \\|\\| b").display(), "a\\|\\|b");
    assert_eq!(pattern("\\|").display(), "\\|");
    let source = "if a || b {}\nlet c = a | b;\nlet f = |x| x;\n";
    assert_eq!(lines("a \\|\\| b", source, false), [1]);
    assert_eq!(lines("a \\| b", source, false), [2]);
    assert_eq!(lines("\\|x\\|", source, false), [3]);
    // Знак кода и разделитель вместе: `||` в коде или слово `let`.
    assert_eq!(lines("\\|\\| | let", source, false), [1, 2, 3]);
    // Голый `|` в коде шаблона разделителем стал, поэтому `a | b` ищет `a` и `b`, а не `a | b`.
    assert_eq!(lines("a | b", source, false), [1, 1, 2, 2]);
}

/// Пробелы вне токенов не значат ничего и между `\` и `|`: так же, как между `:` и `:`.
#[test]
fn whitespace_between_the_backslash_and_the_pipe_does_not_matter() {
    assert_eq!(pattern("a \\ | b").display(), pattern("a \\| b").display());
    assert_eq!(pattern("a \\\n| b").display(), "a\\|b");
}

#[test]
fn display_round_trips_to_an_equal_pattern() {
    for text in [
        "std::env::var",
        "a | b",
        "a | b | c d",
        "\\|",
        "a \\|\\| b | c",
        "\\|x\\| | f(\\|",
        ".unwrap( | .expect(",
        "unsafe fn | unsafe {",
        "a\\| | \\|a",
    ] {
        let parsed = pattern(text);
        let shown = parsed.display();
        let again = Pattern::parse(&shown).unwrap_or_else(|e| panic!("{shown:?}: {e}"));
        assert_eq!(again, parsed, "{text:?} shown as {shown:?}");
        assert_eq!(again.display(), shown, "{text:?}");
    }
}

// --- отказы ---

fn refusal(text: &str) -> String {
    Pattern::parse(text).expect_err(&format!("{text:?} must be refused"))
}

/// Решение 3: пустой вариант — отказ, текст подсказывает `\|`.
#[test]
fn an_empty_alternative_is_refused_and_the_text_hints_at_the_backslash_pipe() {
    for text in ["a || b", "|x|", "a |", "| a", "|", "a | | b", "a |\n"] {
        let err = refusal(text);
        assert!(
            err.contains("empty alternative") && err.contains("\\|"),
            "{text:?}: {err}"
        );
    }
}

/// Решение 2: `\` с любым другим продолжением или в конце — отказ.
#[test]
fn a_backslash_without_a_pipe_is_refused_naming_the_reason() {
    for text in [
        "a \\ b",
        "a \\",
        "\\",
        "a \\\\| b",
        "a \\; b",
        "a \\n",
        "\\ ( | b",
    ] {
        let err = refusal(text);
        assert!(
            err.contains("`\\`") && err.contains("\\|"),
            "{text:?}: {err}"
        );
    }
}

/// Решение 4: одинаковые варианты после разбора — отказ, а не молчаливое схлопывание.
#[test]
fn identical_alternatives_are_refused_not_merged() {
    for text in [
        "a | a",
        "a b | a  b",
        "a::b | a :: b",
        "a | b | a",
        "a\\|b | a \\| b",
    ] {
        let err = refusal(text);
        assert!(err.contains("twice"), "{text:?}: {err}");
    }
    // Контроль: разные варианты, в том числе знак кода против разделителя, принимаются.
    for text in ["a | a b", "a\\|b | a", "a b | b a"] {
        assert!(Pattern::parse(text).is_ok(), "{text}");
    }
}

#[test]
fn the_other_refusals_hold_in_every_alternative() {
    for (text, reason) in [
        ("a | b\"std\"", "literal"),
        ("42 | a", "literal"),
        ("a | b | 'x", "lifetime"),
        ("a | // c", "comment"),
        ("a /* c */ | b", "comment"),
        ("a | b\u{1}", "control"),
        ("", "empty"),
        (" \n\t", "empty"),
    ] {
        let err = refusal(text);
        assert!(err.contains(reason), "{text:?}: {err}");
    }
}

/// Решение 5: атрибут меры `RequiredAttr` альтернатив не берёт; `\|` в нём — знак кода.
#[test]
fn an_attribute_takes_no_alternatives() {
    for attr in [
        "#![deny(unsafe_code)] | #![forbid(unsafe_code)]",
        "#![cfg_attr(a | b)]",
        "#![x]|",
    ] {
        let err = MeasureBuf::parse("required-attr", &format!("attr={attr}"))
            .expect_err(&format!("{attr:?} must be refused"));
        assert!(
            err.contains("attribute") && err.contains("alternative") && err.contains("\\|"),
            "{attr:?}: {err}"
        );
    }
    let escaped = MeasureBuf::parse("required-attr", "attr=#![x(a \\\\| b)]");
    assert!(escaped.is_ok(), "{escaped:?}");
}

// --- вхождения: самый длинный вариант, без перекрытий ---

#[test]
fn an_occurrence_of_any_alternative_is_an_occurrence() {
    let source =
        "use std::rc::Rc;\nstruct Rcx;\nstruct Arc;\nlet y = Arc::new(1);\nlet x: Rc<u8>;\n";
    assert_eq!(lines("Rc | Arc", source, false), [1, 3, 4, 5]);
    assert_eq!(lines("Arc | Rc", source, false), [1, 3, 4, 5]);
}

#[test]
fn the_longest_alternative_wins_in_a_position() {
    // Два вхождения коротких вариантов на разных строках дали бы [1, 2]; победитель — `a b`.
    assert_eq!(lines("a | a b | b", "a\nb\n", false), [1]);
    assert_eq!(spans("a | a b | b", "a\nb\n", false), [(1, 2)]);
    // Порядок записи не решает: длинный вариант записан первым и последним.
    assert_eq!(lines("a b | a", "a\nb\n", false), [1]);
    assert_eq!(lines("a | a b c | a b", "a\nb\nc\n", false), [1]);
}

#[test]
fn alternatives_never_overlap() {
    // `a b` занимает токены 0 и 1; `b c` начиналось бы в токене 1, но он уже занят.
    assert_eq!(lines("a b | b c", "a\nb\nc\n", false), [1]);
    // Остаток после победителя ищется дальше: `a b`, затем `a`.
    assert_eq!(lines("a | a b", "a b\na\n", false), [1, 2]);
    assert_eq!(lines("a | a b", "a b a", false), [1, 1]);
}

#[test]
fn the_scan_moves_by_the_length_of_the_winner() {
    // После `a b c` (3 токена) продолжение с токена 3: `b` там один. Сдвиг на единицу нашёл бы
    // ещё и `b` внутри победителя.
    assert_eq!(lines("a b c | b", "a b c\nb\n", false), [1, 2]);
    assert_eq!(lines("a b c | b", "a b c b", false), [1, 1]);
    // Победитель `a b c d` занимает все четыре токена; `c d` внутри него вхождением не становится.
    assert_eq!(lines("a b c d | a | c d", "a b c d", false), [1]);
}

#[test]
fn the_result_does_not_depend_on_the_order_of_alternatives() {
    let variants = ["a", "a b", "b c", "b", "c a b"];
    let source = "a b c a b\nb c\nc a b\nb\na\nc\n";
    let reference = lines(&variants.join(" | "), source, false);
    assert!(
        reference.len() >= 5,
        "the control must find something: {reference:?}"
    );
    let all = permutations(&variants);
    assert_eq!(all.len(), 120);
    for order in all {
        let text = order.join(" | ");
        assert_eq!(lines(&text, source, false), reference, "{text}");
        assert_eq!(
            spans(&text, source, false),
            spans(&variants.join(" | "), source, false),
            "{text}"
        );
    }
}

// --- production_only ---

/// `x }` в production-коде, за ним `#` атрибута элемента под `#[cfg(test)]`.
const STRADDLE: &str = "fn f() { x }\n#[cfg(test)]\nfn skipped() {}\n";

#[test]
fn production_only_counts_the_longest_alternative_that_lies_in_production_code() {
    // Самый длинный вариант `x } #` задевает тестовый элемент; короткий `x` — нет: считается он.
    assert_eq!(spans("x } # | x", STRADDLE, true), [(1, 1)]);
    // Без `production_only` победитель — самый длинный, и он простирается до атрибута.
    assert_eq!(spans("x } # | x", STRADDLE, false), [(1, 2)]);
    // Порядок записи и здесь не решает.
    assert_eq!(spans("x | x } #", STRADDLE, true), [(1, 1)]);
}

#[test]
fn production_only_drops_a_position_whose_every_matching_alternative_touches_test_code() {
    assert_eq!(lines("x } # | } #", STRADDLE, true), Vec::<usize>::new());
    assert_eq!(lines("x } # | } #", STRADDLE, false), [1]);
}

#[test]
fn production_only_with_alternatives_skips_test_items_and_keeps_production() {
    let source = "fn prod() { Rc::new(1); Arc::new(1); }\n#[cfg(test)]\nmod tests {\n    fn t() { Rc::new(2); Arc::new(2); }\n}\nfn prod2() { Arc::new(3); }\n";
    assert_eq!(lines("Rc | Arc", source, true), [1, 1, 6]);
    assert_eq!(lines("Rc | Arc", source, false), [1, 1, 4, 4, 6]);
}

#[test]
fn a_match_with_alternatives_never_bridges_a_skipped_item() {
    let bridged = "std\n#[cfg(test)]\nfn skipped() {}\n::env::var\n";
    assert_eq!(
        lines("std::env::var | std::env::vars", bridged, true),
        Vec::<usize>::new()
    );
}
