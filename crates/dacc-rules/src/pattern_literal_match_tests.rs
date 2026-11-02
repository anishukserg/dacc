//! Тесты вхождений атома в токены файла (решение 70, работа w-pattern-string-literal): точное
//! значение, начало значения, свёртка ASCII, раскрытые экранировки и сырые строки в файле, литералы
//! без значения, `production_only`.

use crate::pattern::Pattern;
use crate::scan::parse_file;

fn pattern(text: &str) -> Pattern {
    Pattern::parse(text).unwrap_or_else(|e| panic!("{text:?}: {e}"))
}

/// Строки вхождений шаблона в текст; `production_only` пропускает тестовый код.
fn lines(pattern_text: &str, source: &str, production_only: bool) -> Vec<usize> {
    let parsed = parse_file(source).expect("source lexes");
    pattern(pattern_text).occurrences(&parsed, production_only)
}

/// Файл из пяти строк с литералами одного корня и разных регистров.
const FIVE: &str = "f(\"a\");\nf(\"ab\");\nf(\"A\");\nf(\"AB\");\nf(\"b\");\n";

#[test]
fn an_exact_atom_matches_the_whole_value_only() {
    assert_eq!(lines(r#""a""#, FIVE, false), [1]);
    assert_eq!(lines(r#""ab""#, FIVE, false), [2]);
    assert_eq!(lines(r#""c""#, FIVE, false), Vec::<usize>::new());
}

#[test]
fn a_prefix_atom_matches_the_start_of_the_value() {
    assert_eq!(lines(r#""a"*"#, FIVE, false), [1, 2]);
    assert_eq!(lines(r#""ab"*"#, FIVE, false), [2]);
    assert_eq!(lines(r#""A"*"#, FIVE, false), [3, 4]);
}

#[test]
fn a_folded_atom_ignores_the_case_of_ascii_letters() {
    assert_eq!(lines(r#"i"a""#, FIVE, false), [1, 3]);
    assert_eq!(lines(r#"i"A""#, FIVE, false), [1, 3]);
    assert_eq!(lines(r#"i"a"*"#, FIVE, false), [1, 2, 3, 4]);
    assert_eq!(lines(r#"i"Ab""#, FIVE, false), [2, 4]);
}

/// Свёртка касается только ASCII; префикс не режет букву; значение сравнивается как текст.
#[test]
fn folding_and_prefixes_work_on_text_including_non_ascii() {
    let source =
        "f(\"é\");\nf(\"É\");\nf(\"éa\");\nf(\"ÉA\");\nf(\"è\");\nf(\"日本\");\nf(\"ßa\");\n";
    assert_eq!(lines(r#"i"é""#, source, false), [1]);
    assert_eq!(lines(r#"i"É""#, source, false), [2]);
    assert_eq!(lines(r#"i"éA""#, source, false), [3]);
    assert_eq!(lines(r#"i"éa"*"#, source, false), [3]);
    assert_eq!(lines(r#""é"*"#, source, false), [1, 3]);
    assert_eq!(lines(r#"i"É"*"#, source, false), [2, 4]);
    assert_eq!(lines(r#""日"*"#, source, false), [6]);
    assert_eq!(lines(r#""日本""#, source, false), [6]);
    assert_eq!(lines(r#"i"ß"*"#, source, false), [7]);
    assert_eq!(lines(r#"i"SS"*"#, source, false), Vec::<usize>::new());
}

#[test]
fn a_raw_atom_and_a_plain_atom_with_one_value_find_the_same_places() {
    let source = "f(\"a\");\nf(r\"a\");\nf(r#\"a\"#);\nf(r##\"a\"##);\nf(\"b\");\n";
    for text in [r#""a""#, r#"r"a""#, r###"r#"a"#"###, r#""\u{61}""#] {
        assert_eq!(lines(text, source, false), [1, 2, 3, 4], "{text}");
    }
}

/// Значение — раскрытое, как его видит компилятор, с обеих сторон: `"a\tb"` равен строке с
/// настоящей табуляцией, а `r"a\tb"` — нет.
#[test]
fn the_value_is_compared_after_the_escapes_are_expanded_on_both_sides() {
    let file = "f(\"a\\tb\");\nf(\"a\tb\");\nf(r\"a\\tb\");\nf(\"a\\\\tb\");\n";
    // Строки: 1 — `a<TAB>b` (escape), 2 — `a<TAB>b` (настоящая), 3 — сырая `a\tb`, 4 — `a\tb` (escape `\\`).
    assert_eq!(lines(r#""a\tb""#, file, false), [1, 2]);
    assert_eq!(lines("\"a\tb\"", file, false), [1, 2]);
    assert_eq!(lines(r#"r"a\tb""#, file, false), [3, 4]);
    assert_eq!(lines(r#""a\\tb""#, file, false), [3, 4]);
}

#[test]
fn hex_and_unicode_escapes_and_continuations_in_the_file_are_expanded() {
    let source =
        "f(\"\\x41\\u{42}C\");\nf(\"AB\\\n      C\");\nf(\"A\\u{0042}\\u{43}\");\nf(\"ABD\");\n";
    // Строка с продолжением занимает строки 2 и 3, поэтому третий вызов на строке 4, четвёртый на 5.
    assert_eq!(lines(r#""ABC""#, source, false), [1, 2, 4]);
    assert_eq!(lines(r#""\u{41}BC""#, source, false), [1, 2, 4]);
    assert_eq!(lines(r#""AB"*"#, source, false), [1, 2, 4, 5]);
    assert_eq!(lines(r#"i"abc""#, source, false), [1, 2, 4]);
}

#[test]
fn a_file_string_with_a_wrong_escape_matches_nothing_and_does_not_stop_the_lexer() {
    let source = "f(\"a\\qb\");\nf(\"a\");\nf(\"\\x80\");\nf(\"a\\u{D800}\");\nf(\"ok\");\n";
    for text in [
        r#""a""#,
        r#""a"*"#,
        r#"i"a"*"#,
        r#""a\\qb""#,
        r#"r"a\qb""#,
        r#"r"a\qb"*"#,
    ] {
        let found = lines(text, source, false);
        assert!(
            !found.contains(&1) && !found.contains(&3) && !found.contains(&4),
            "{text}: {found:?}"
        );
    }
    // Строки за неверной читаются, и их номера верны.
    assert_eq!(lines(r#""a""#, source, false), [2]);
    assert_eq!(lines(r#""ok""#, source, false), [5]);
}

/// Байтовые и C-строки, символы и числа литералы без значения: ни один атом с ними не совпадает.
#[test]
fn byte_strings_chars_and_numbers_match_no_atom() {
    let source = "f(b\"a\");\nf(br\"a\");\nf(c\"a\");\nf(cr\"a\");\nf('a');\nf(b'a');\nf(1);\nf(1.5);\nf(\"a\");\n";
    for text in [r#""a""#, r#""a"*"#, r#"i"a""#, r#"i"a"*"#, r#"r"a""#] {
        assert_eq!(lines(text, source, false), [9], "{text}");
    }
}

/// Литерал вне атома не сопоставляется ни с чем, как раньше: шаблон без атома не ловит вызов с
/// аргументом-строкой, а шаблон с атомом ловит.
#[test]
fn a_literal_outside_an_atom_is_matched_by_nothing() {
    let source = "foo(\"x\");\nfoo(1);\nfoo();\n";
    assert_eq!(lines("foo ( )", source, false), [3]);
    assert_eq!(lines("foo (", source, false), [1, 2, 3]);
    assert_eq!(lines(r#"foo ( "x" )"#, source, false), [1]);
    assert_eq!(lines(r#"foo ( "x"* )"#, source, false), [1]);
    assert_eq!(lines(r#"foo ( "y" )"#, source, false), Vec::<usize>::new());
}

#[test]
fn an_atom_sits_in_a_sequence_with_identifiers_and_signs() {
    let source =
        "let a = std::env::var(\"A\");\nlet b = std::env::var(\"B\");\nlet c = var(\"A\");\n";
    assert_eq!(lines(r#"env :: var ( "A" )"#, source, false), [1]);
    assert_eq!(lines(r#"var ( "A" )"#, source, false), [1, 3]);
    assert_eq!(lines(r#"( "A" | ( "B""#, source, false), [1, 2, 3]);
    assert_eq!(lines(r#"= var ( "A""#, source, false), [3]);
}

#[test]
fn strings_in_comments_are_not_literals_but_strings_in_attributes_are() {
    let source = "// \"a\"\n/* \"a\" */\n#[doc = \"a\"]\nfn f() {}\n";
    assert_eq!(lines(r#""a""#, source, false), [3]);
}

#[test]
fn the_places_of_a_multi_line_literal_run_from_its_first_line_to_its_last() {
    let source =
        "const A: &str = \"x\";\nconst B: &str = \"ab\ncd\";\nconst C: &str = r#\"ab\ncd\"#;\n";
    let parsed = parse_file(source).expect("lexes");
    assert_eq!(
        pattern(r#""ab\ncd""#).spans(&parsed, false),
        [(2, 3), (4, 5)]
    );
}

#[test]
fn production_only_does_not_look_in_test_code_for_an_atom_either() {
    let source = "fn prod() { f(\"a\"); }\n#[cfg(test)]\nmod tests {\n    fn t() { f(\"a\"); }\n}\nfn prod2() { f(\"ab\"); }\n";
    assert_eq!(lines(r#""a""#, source, true), [1]);
    assert_eq!(lines(r#""a""#, source, false), [1, 4]);
    assert_eq!(lines(r#""a"*"#, source, true), [1, 6]);
    assert_eq!(lines(r#""a"*"#, source, false), [1, 4, 6]);
    // Мост через вырезанный тестовый элемент не строится и с атомом.
    let bridged = "f(\n#[cfg(test)]\nfn skipped() {}\n\"a\")\n";
    assert_eq!(lines(r#"f ( "a""#, bridged, true), Vec::<usize>::new());
    assert_eq!(lines(r#"f ( "a""#, "f(\n\"a\")\n", true), [1]);
}

/// Вхождения с атомом не перекрываются, и в позиции побеждает самый длинный вариант, в любом порядке.
#[test]
fn the_longest_alternative_wins_with_atoms_too() {
    let source = "f(\"a\", \"b\");\n";
    let parsed = parse_file(source).expect("lexes");
    // Без длинного варианта два вхождения, с ним одно.
    assert_eq!(pattern(r#""a" | "b""#).spans(&parsed, false).len(), 2);
    for text in [
        r#""a" | "b" | "a" , "b""#,
        r#""a" , "b" | "b" | "a""#,
        r#""a"* | "b"* | "a" , "b""#,
        r#""b" | i"a" , i"B" | "a""#,
    ] {
        assert_eq!(pattern(text).spans(&parsed, false), [(1, 1)], "{text}");
    }
}
