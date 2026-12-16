//! Тесты значения строкового литерала (решение 70, работа w-pattern-string-literal): лексер отдаёт
//! обычную и сырую строку с содержимым, а значение — раскрытое, как его видит компилятор. Всё
//! остальное (байтовые и C-строки, символы, числа) остаётся литералом без содержимого.

use std::borrow::Cow;

use crate::lexer::{lex, Tok};

/// Значение первого токена текста: он обязан быть строкой; `None` — экранировка неверна.
fn value(source: &str) -> Option<String> {
    let (toks, _) = lex(source).unwrap_or_else(|e| panic!("{source:?}: {e}"));
    let tok = toks[0].tok;
    match tok {
        Tok::Str(s) => s.value().map(Cow::into_owned),
        Tok::Ident(_) | Tok::Punct(_) | Tok::Lit | Tok::Lifetime => {
            panic!("{source:?} is not a string token: {tok:?}")
        }
    }
}

fn is_opaque(source: &str) -> bool {
    let (toks, _) = lex(source).unwrap_or_else(|e| panic!("{source:?}: {e}"));
    toks.len() == 1 && toks[0].tok == Tok::Lit
}

#[test]
fn a_plain_string_without_escapes_is_its_text() {
    assert_eq!(value(r#""abc""#).as_deref(), Some("abc"));
    assert_eq!(value(r#""""#).as_deref(), Some(""));
    assert_eq!(value("\"é ß 日本\"").as_deref(), Some("é ß 日本"));
    assert_eq!(value("\"two\nlines\"").as_deref(), Some("two\nlines"));
}

#[test]
fn simple_escapes_are_expanded() {
    assert_eq!(
        value(r#""a\nb\rc\td\\e\0f\"g\'h""#).as_deref(),
        Some("a\nb\rc\td\\e\0f\"g'h")
    );
}

#[test]
fn hex_escapes_stop_at_the_ascii_range() {
    assert_eq!(value(r#""\x41\x7f\x00""#).as_deref(), Some("A\u{7f}\0"));
    for bad in [r#""\x80""#, r#""\xff""#, r#""\x4""#, r#""\xg1""#, r#""\x""#] {
        assert_eq!(value(bad), None, "{bad}");
    }
}

#[test]
fn unicode_escapes_hold_one_to_six_digits_of_a_scalar() {
    assert_eq!(value(r#""\u{41}""#).as_deref(), Some("A"));
    assert_eq!(
        value(r#""\u{0041}\u{1F600}""#).as_deref(),
        Some("A\u{1F600}")
    );
    assert_eq!(value(r#""\u{4_1}""#).as_deref(), Some("A"));
    assert_eq!(value(r#""\u{41_}""#).as_deref(), Some("A"));
    assert_eq!(value(r#""\u{4__1}""#).as_deref(), Some("A"));
    assert_eq!(value(r#""\u{10FFFF}""#).as_deref(), Some("\u{10FFFF}"));
    for bad in [
        r#""\u{}""#,
        r#""\u{_41}""#,
        r#""\u{_}""#,
        r#""\u{1234567}""#,
        r#""\u{D800}""#,
        r#""\u{DFFF}""#,
        r#""\u{110000}""#,
        r#""\u41""#,
        r#""\u{41""#,
        r#""\u{zz}""#,
    ] {
        assert_eq!(value(bad), None, "{bad}");
    }
}

#[test]
fn a_line_continuation_skips_the_newline_and_the_blanks_after_it() {
    assert_eq!(value("\"a\\\n    b\"").as_deref(), Some("ab"));
    assert_eq!(value("\"a\\\n\t \n\n  b\"").as_deref(), Some("ab"));
    assert_eq!(value("\"a\\\r\n   b\"").as_deref(), Some("ab"));
    // Пропускаются только пробел, табуляция и переводы строки; `\` в конце после текста — не он.
    assert_eq!(value("\"a\\\n b c\"").as_deref(), Some("ab c"));
}

#[test]
fn a_line_end_in_the_source_is_a_line_feed_and_a_bare_carriage_return_is_wrong() {
    assert_eq!(value("\"a\r\nb\"").as_deref(), Some("a\nb"));
    assert_eq!(value("\"a\rb\""), None);
    assert_eq!(value("r\"a\r\nb\"").as_deref(), Some("a\nb"));
    assert_eq!(value("r\"a\rb\""), None);
}

#[test]
fn an_unknown_escape_makes_the_value_absent_and_does_not_stop_the_lexer() {
    for bad in [r#""a\qb""#, r#""\ ""#, r#""\é""#, r#""\1""#, r#""\a""#] {
        assert_eq!(value(bad), None, "{bad}");
    }
    // Лексер идёт дальше: строка за неверной читается, номера строк верны.
    let (toks, _) = lex("\"a\\qb\"\n\"ok\"").expect("lexes");
    assert_eq!(toks.len(), 2);
    assert_eq!(toks[1].line, 2);
    let tok = toks[1].tok;
    match tok {
        Tok::Str(s) => assert_eq!(s.value().as_deref(), Some("ok")),
        Tok::Ident(_) | Tok::Punct(_) | Tok::Lit | Tok::Lifetime => panic!("{tok:?}"),
    }
}

#[test]
fn a_raw_string_is_its_text_with_no_escapes() {
    assert_eq!(value(r#"r"a\tb""#).as_deref(), Some(r"a\tb"));
    assert_eq!(value(r##"r#"a"b"#"##).as_deref(), Some("a\"b"));
    assert_eq!(value(r###"r##"a"#b"##"###).as_deref(), Some("a\"#b"));
    assert_eq!(value(r#"r"""#).as_deref(), Some(""));
    assert_eq!(value("r\"two\nlines\"").as_deref(), Some("two\nlines"));
}

#[test]
fn only_plain_and_raw_strings_have_a_value() {
    for source in [
        r#"b"a""#,
        r#"br"a""#,
        r##"br#"a"#"##,
        r#"c"a""#,
        r#"cr"a""#,
        "'a'",
        r"'\n'",
        "b'a'",
        "1",
        "1.5f32",
        "0x1F",
        "1_000u64",
    ] {
        assert!(is_opaque(source), "{source}");
    }
}

#[test]
fn a_raw_identifier_and_a_word_before_a_quote_are_still_identifiers() {
    let (toks, _) = lex("r#type").expect("lexes");
    assert_eq!(toks.len(), 1);
    assert_eq!(toks[0].tok, Tok::Ident("r#type"));
    let (toks, _) = lex("ir\"a\"").expect("lexes");
    assert_eq!(toks[0].tok, Tok::Ident("ir"));
    assert!(matches!(toks[1].tok, Tok::Str(_)));
}

/// Смещения в байтах: по ним видно, что токены идут вплотную (`i"a"*`), а не через пробел.
#[test]
fn tokens_carry_byte_offsets_so_adjacency_is_visible() {
    let source = "ab \"c\"*  é r\"d\"";
    let (toks, _) = lex(source).expect("lexes");
    let spans: Vec<(usize, usize)> = toks.iter().map(|t| (t.start, t.stop)).collect();
    assert_eq!(spans, [(0, 2), (3, 6), (6, 7), (9, 11), (12, 16)]);
    for token in &toks {
        assert!(source.is_char_boundary(token.start) && source.is_char_boundary(token.stop));
    }
}
