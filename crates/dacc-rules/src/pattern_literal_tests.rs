//! Тесты атома в шаблоне лексем (решение 70, работа w-pattern-string-literal): записи атома, их
//! канонический текст и отказы с названной причиной. Вхождения в файлах — в
//! `pattern_literal_match_tests.rs`, ручка храповика — в `loosen_literal_tests.rs`.

use crate::pattern::Pattern;
use crate::scan::parse_file;

fn pattern(text: &str) -> Pattern {
    Pattern::parse(text).unwrap_or_else(|e| panic!("{text:?}: {e}"))
}

fn refusal(text: &str) -> String {
    Pattern::parse(text).expect_err(text)
}

fn lines(pattern_text: &str, source: &str) -> Vec<usize> {
    let parsed = parse_file(source).expect("source lexes");
    pattern(pattern_text).occurrences(&parsed, false)
}

// --- записи атома ---

#[test]
fn every_form_of_an_atom_parses_and_shows_canonically() {
    for (text, shown) in [
        (r#""a""#, r#""a""#),
        (r#"r"a""#, r#""a""#),
        (r###"r#"a"#"###, r#""a""#),
        (r#""a"*"#, r#""a"*"#),
        (r#"i"a""#, r#"i"a""#),
        (r#"i"a"*"#, r#"i"a"*"#),
        (r#"r"a"*"#, r#""a"*"#),
        (r###"r#"a"#*"###, r#""a"*"#),
        (r###"r#"a"b"#"###, r#""a\"b""#),
        (r#""a\tb""#, r#""a\tb""#),
        (r#"r"a\tb""#, r#""a\\tb""#),
        (r#""\u{41}\x42""#, r#""AB""#),
        (r#""é""#, r#""é""#),
        (r#""a|b""#, r#""a|b""#),
        (r#""http://x""#, r#""http://x""#),
        (r#""/* x */""#, r#""/* x */""#),
        ("\"a\\\n    b\"", r#""ab""#),
        ("\"a\tb\"", r#""a\tb""#),
        (r#""\0\u{1}""#, r#""\0\u{1}""#),
        (r#""" "#, r#""""#),
    ] {
        assert_eq!(pattern(text).display(), shown, "{text}");
    }
}

/// Круг «текст — шаблон — текст»: разбор показанного даёт равный шаблон, и показ идемпотентен.
#[test]
fn the_shown_text_of_a_pattern_with_atoms_parses_to_the_same_pattern() {
    for text in [
        r#""a""#,
        r#""a"*"#,
        r#"i"a""#,
        r#"i"a"*"#,
        r#"i "a""#,
        r#""a" *"#,
        r#""a" **"#,
        r#""a"* *"#,
        r#"x "a" y"#,
        r#"f ( "a" , "b"* )"#,
        r#"r # "a""#,
        r###"r#"a"b"# | "a\\b""###,
        r#""a" "b" | i "c""#,
        r#"( "ANGARABASE_"* | , "ANGARABASE_"*"#,
        "\"a\tb\nc\"",
    ] {
        let first = pattern(text);
        let shown = first.display();
        let second = pattern(&shown);
        assert_eq!(first, second, "{text} shown as {shown}");
        assert_eq!(second.display(), shown, "{text}");
    }
}

/// Между идентификатором и атомом и между атомом и знаком кода `*` пробел остаётся: без него
/// показанное значило бы другое (пункт 10).
#[test]
fn the_canonical_text_keeps_the_space_that_changes_the_meaning() {
    for (text, shown) in [
        (r#""a" *"#, r#""a" *"#),
        (r#""a"*"#, r#""a"*"#),
        (r#""a"* *"#, r#""a"* *"#),
        (r#""a"**"#, r#""a"* *"#),
        (r#"i "a""#, r#"i "a""#),
        (r#"i"a""#, r#"i"a""#),
        (r#"x "a""#, r#"x "a""#),
        (r#""a" x"#, r#""a" x"#),
        (r#""a" "b""#, r#""a" "b""#),
        (r#"f ( "a" )"#, r#"f("a")"#),
        (r#"r # "a""#, r##"r #"a""##),
    ] {
        assert_eq!(pattern(text).display(), shown, "{text}");
    }
    // Без пробела это другая запись: `"a" *` — атом и знак, `"a"*` — один атом.
    assert_ne!(pattern(r#""a" *"#), pattern(r#""a"*"#));
    assert_ne!(pattern(r#"i "a""#), pattern(r#"i"a""#));
}

#[test]
fn a_pipe_inside_an_atom_is_not_a_separator_and_outside_it_still_is() {
    assert_eq!(pattern(r#""a|b""#).variants().len(), 1);
    assert_eq!(pattern(r#""a" | "b""#).variants().len(), 2);
    assert_eq!(pattern(r#"a | "x|y" | b"#).variants().len(), 3);
    let source = "f(\"a|b\");\nf(\"a\");\nf(\"b\");\n";
    assert_eq!(lines(r#""a|b""#, source), [1]);
    assert_eq!(lines(r#""a" | "b""#, source), [2, 3]);
    // Знак кода `\|` рядом с атомом по-прежнему знак кода.
    assert_eq!(pattern(r#""a" \| "b""#).variants().len(), 1);
}

#[test]
fn a_raw_atom_and_a_plain_atom_with_one_value_are_one_and_the_same() {
    assert_eq!(pattern(r#"r"a""#), pattern(r#""a""#));
    assert_eq!(pattern(r###"r#"a"#"###), pattern(r#""a""#));
    assert_eq!(pattern(r#""a\u{62}""#), pattern(r#""ab""#));
    assert_ne!(pattern(r#"r"a\tb""#), pattern(r#""a\tb""#));
    // Значение одно — вариант повторён.
    for text in [
        r#""a" | r"a""#,
        r###""a" | r#"a"#"###,
        r#""ab" | "a\u{62}""#,
        r#""a"* | r"a"*"#,
        r#"i"a" | i"a""#,
    ] {
        let err = refusal(text);
        assert!(err.contains("twice"), "{text}: {err}");
    }
    // Разные признаки — разные варианты.
    for text in [
        r#""a" | "a"*"#,
        r#""a" | i"a""#,
        r#""a"* | i"a"*"#,
        r#"i"a" | i"A""#,
    ] {
        assert_eq!(pattern(text).variants().len(), 2, "{text}");
    }
}

#[test]
fn what_is_close_to_an_atom_but_not_one_stays_an_identifier_a_sign_or_a_literal_without_a_value() {
    // `i` и `"a"` через пробел — идентификатор и атом.
    assert_eq!(pattern(r#"i "a""#).variants()[0].display(), r#"i "a""#);
    // Атом, затем атом и атом, затем слово — три и два элемента, а не слитые.
    assert_eq!(pattern(r#""a""b""#).display(), r#""a" "b""#);
    assert_eq!(pattern(r#""a"x"#).display(), r#""a" x"#);
    // Сырой атом после идентификатора через пробел — идентификатор и атом.
    assert_eq!(pattern(r#"i r"a""#).display(), r#"i "a""#);
}

// --- отказы ---

#[test]
fn another_identifier_directly_before_a_quote_is_refused_naming_it() {
    for (text, name) in [
        (r#"x"a""#, "x"),
        (r#"ab"a""#, "ab"),
        (r#"ir"a""#, "ir"),
        (r#"I"a""#, "I"),
        (r#"ii"a""#, "ii"),
        (r###"r#x"a""###, "r#x"),
    ] {
        let err = refusal(text);
        assert!(
            err.contains("identifier") && err.contains(&format!("`{name}`")),
            "{text}: {err}"
        );
        assert!(
            err.contains("`i`"),
            "the reason names the one allowed prefix: {err}"
        );
    }
    // Контроль: через пробел это идентификатор и атом.
    for text in [r#"x "a""#, r#"ir "a""#, r#"I "a""#] {
        assert_eq!(pattern(text).variants().len(), 1, "{text}");
    }
}

#[test]
fn a_raw_atom_takes_only_the_star_suffix() {
    assert!(refusal(r#"ir"a""#).contains("raw"));
    assert!(refusal(r###"ir#"a"#"###).contains("raw"));
    assert_eq!(pattern(r#"r"a"*"#).display(), r#""a"*"#);
}

#[test]
fn literals_without_a_value_in_the_file_are_still_refused() {
    for text in [
        r#"b"a""#,
        r#"br"a""#,
        r###"br#"a"#"###,
        r#"c"a""#,
        r#"cr"a""#,
        "42",
        "1.5",
        "0xFF",
        "'x'",
        "b'x'",
        r#"a | b"a""#,
    ] {
        let err = refusal(text);
        assert!(err.contains("literal"), "{text}: {err}");
        assert!(
            err.contains("string"),
            "the reason names the form that works: {err}"
        );
    }
    let err = refusal("'a");
    assert!(err.contains("lifetime"), "{err}");
}

#[test]
fn a_bad_escape_in_an_atom_is_refused() {
    for text in [
        r#""a\qb""#,
        r#""\x80""#,
        r#""\u{D800}""#,
        r#""\u{110000}""#,
        r#""\u{}""#,
        r#""\1""#,
        r#"i"a\qb""#,
        r#""a\qb"*"#,
        r#""a\|b""#,
    ] {
        let err = refusal(text);
        assert!(err.contains("escape"), "{text}: {err}");
    }
    // Сырой атом экранировок не знает: `\q` в нём — две буквы значения.
    assert_eq!(pattern(r#"r"a\qb""#).display(), r#""a\\qb""#);
}

#[test]
fn an_empty_prefix_or_folded_atom_is_refused_and_the_exact_empty_one_is_not() {
    let err = refusal(r#"""*"#);
    assert!(
        err.contains("empty") && err.contains("every string"),
        "{err}"
    );
    for text in [r#"i"""#, r#"i""*"#, r#"r""*"#] {
        let err = refusal(text);
        assert!(err.contains("empty"), "{text}: {err}");
    }
    assert_eq!(pattern(r#""""#).display(), r#""""#);
    assert_eq!(pattern(r#"r"""#).display(), r#""""#);
    // С пробелом это пустой точный атом и знак кода.
    assert_eq!(pattern(r#""" *"#).display(), r#""" *"#);
}

#[test]
fn an_unterminated_string_or_a_control_character_is_refused() {
    for (text, reason) in [
        (r#""open"#, "unterminated"),
        (r#"r"open"#, "unterminated"),
        (r###"r#"open"###, "unterminated"),
        (r#"a "open"#, "unterminated"),
    ] {
        let err = refusal(text);
        assert!(err.contains(reason), "{text}: {err}");
    }
    let err = refusal(&format!("\"a{}b\"", '\u{1}'));
    assert!(err.contains("control"), "{err}");
}

/// Комментарий ищет лексер, а не подстрока `//` или `/*`: атом может нести `http://` и `/*`.
#[test]
fn a_comment_is_found_by_the_lexer_not_by_a_substring() {
    for text in [
        r#""http://x""#,
        r#""https://example.org/a" | b"#,
        r#""/* x */""#,
        r#""//""#,
        r#"f( "a//b" )"#,
        r###"r#"//"#"###,
    ] {
        assert!(Pattern::parse(text).is_ok(), "{text}");
    }
    for text in [
        "a // b",
        "a /* b */",
        "// a",
        "/* a */ b",
        "a /* open",
        r#""a" // "b""#,
        r#""a" /* "b" */"#,
        r#"/* x */ "a""#,
    ] {
        let err = refusal(text);
        assert!(err.contains("comment"), "{text}: {err}");
    }
}

/// Атрибут `RequiredAttr` атомов не берёт: строка в нём отказ прежним текстом.
#[test]
fn an_attribute_takes_no_atoms_and_is_refused_with_the_old_text() {
    let old = "attribute holds a literal — a literal has no content in the token stream and cannot be matched";
    for text in [
        r#"#![doc = "x"]"#,
        r#"#![doc = r"x"]"#,
        r###"#![doc = r#"x"#]"###,
        r#"#![doc = i"x"]"#,
        r#"#![doc = "x"*]"#,
        r#"#![cfg(feature = "x")]"#,
        "#![doc = 5]",
    ] {
        let err = crate::attr::parse(text).map(|_| ()).expect_err(text);
        assert_eq!(err, old, "{text}");
    }
    assert!(crate::attr::parse("#![forbid(unsafe_code)]").is_ok());
}
