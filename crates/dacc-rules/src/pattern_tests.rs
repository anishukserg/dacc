//! Тесты шаблона лексем: разбор, вхождения в токенах файла, сравнение для ручки ослабления.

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

// --- разбор ---

#[test]
fn a_pattern_is_a_sequence_of_identifiers_and_punctuation() {
    assert_eq!(pattern("Rc").display(), "Rc");
    assert_eq!(pattern("std::env::var").display(), "std::env::var");
    assert_eq!(pattern(".unwrap()").display(), ".unwrap()");
    assert_eq!(pattern("unsafe   fn").display(), "unsafe fn");
    assert_eq!(pattern("Rc < RefCell").display(), "Rc<RefCell");
}

#[test]
fn whitespace_is_not_part_of_a_pattern() {
    let a = pattern("std::env::var");
    for same in [
        "std :: env :: var",
        "std::env::\n    var",
        "\tstd::env::var  ",
    ] {
        assert_eq!(pattern(same).display(), a.display(), "{same:?}");
        assert!(pattern(same).is_part_of(&a) && a.is_part_of(&pattern(same)));
    }
}

#[test]
fn malformed_patterns_are_refused_with_a_reason() {
    for (text, reason) in [
        ("", "empty"),
        (" \n\t", "empty"),
        ("b\"std\"", "literal"),
        ("42", "literal"),
        ("'a", "lifetime"),
        ("'x'", "literal"),
        ("// Rc", "comment"),
        ("Rc /* x */", "comment"),
        ("\"open", "unterminated"),
        ("Rc\u{1}", "control"),
    ] {
        let err = Pattern::parse(text).expect_err(text);
        assert!(err.contains(reason), "{text:?}: {err}");
    }
}

// --- вхождения: лексемы, а не текст ---

#[test]
fn a_pattern_matches_tokens_not_substrings() {
    let source = "use std::rc::Rc;\nstruct Rcx;\nstruct Arc;\nfn rc() {}\nlet x: Rc<u8>;\n";
    assert_eq!(lines("Rc", source, false), [1, 5]);
}

#[test]
fn a_path_pattern_matches_the_whole_path_only() {
    let source = "let a = std::env::var(\"A\");\nlet b = std::env::var_os(\"B\");\nlet c = env::var(\"C\");\n";
    assert_eq!(lines("std::env::var", source, false), [1]);
    // Короче — шире: `env::var` ловит и полный путь, и вызов после `use std::env`.
    assert_eq!(lines("env::var", source, false), [1, 3]);
    assert_eq!(lines("var", source, false), [1, 3]);
}

#[test]
fn a_pattern_spans_whitespace_comments_and_lines() {
    let source = "let a = std ::\n    env /* skip */ ::\n    var(\"A\");\n";
    assert_eq!(lines("std::env::var", source, false), [1]);
}

#[test]
fn comments_and_literals_hold_no_tokens() {
    let source = r##"// Rc in a line comment
/* Rc in a block comment /* nested Rc */ still Rc */
/// Rc in a doc comment
//! Rc in an inner doc comment
const A: &str = "Rc in a string";
const B: &str = r#"Rc in a raw "string" "#;
const C: &[u8] = b"Rc in a byte string";
const D: &str = "multi
line Rc";
#[doc = "Rc in an attribute string"]
fn f() {}
"##;
    assert_eq!(lines("Rc", source, false), Vec::<usize>::new());
    // Тот же токен в коде рядом с литералами находится.
    let with_code = format!("{source}type T = Rc<u8>;\n");
    assert_eq!(lines("Rc", &with_code, false), [12]);
}

/// Лексер не сбивается на символах, временах жизни, сырых идентификаторах и не-ASCII, а номера
/// строк после многострочных литералов и комментариев остаются верными.
#[test]
fn lines_and_tokens_survive_the_awkward_lexemes() {
    let source = "fn f<'a>(x: &'a Rc<u8>) -> char { '{' }\n\
                  const S: &str = \"two\nlines\";\n\
                  /* block\n comment */\n\
                  fn é() { let r#type = Rc::new('}'); println!(\"{}\", Rc::strong_count(&r#type)); }\n";
    assert_eq!(lines("Rc", source, false), [1, 6, 6]);
    assert_eq!(lines("r#type", source, false), [6, 6]);
    assert_eq!(lines("type", source, false), Vec::<usize>::new());
}

#[test]
fn matches_do_not_overlap() {
    assert_eq!(lines("a a", "a a a a a", false), [1, 1]);
    assert_eq!(lines(": :", "x::y::z", false), [1, 1]);
}

#[test]
fn a_pattern_may_start_in_a_macro_body_or_an_attribute() {
    let source = "macro_rules! m { () => { Rc::new(1) }; }\n#[derive(Clone)]\nstruct S(Rc<u8>);\n";
    assert_eq!(lines("Rc", source, false), [1, 3]);
    assert_eq!(lines("derive", source, false), [2]);
}

// --- вхождения: тестовый код ---

const WITH_TEST_MOD: &str = "fn prod() { Rc::new(1); }\n#[cfg(test)]\nmod tests {\n    fn t() { Rc::new(2); }\n}\nfn prod2() { Rc::new(3); }\n";

#[test]
fn production_only_skips_items_under_cfg_test() {
    assert_eq!(lines("Rc", WITH_TEST_MOD, true), [1, 6]);
    assert_eq!(lines("Rc", WITH_TEST_MOD, false), [1, 4, 6]);
}

#[test]
fn production_only_follows_the_lexer_definition_of_test_code() {
    let not_test = "#[cfg(not(test))]\nfn a() { Rc::new(1); }\n#[cfg(any(test, unix))]\nfn b() { Rc::new(2); }\n";
    assert_eq!(lines("Rc", not_test, true), [2, 4]);
    let all_test = "#[cfg(all(test, unix))]\nfn a() { Rc::new(1); }\n";
    assert_eq!(lines("Rc", all_test, true), Vec::<usize>::new());
    // `#[test]` без `cfg(test)` лексер тестом не считает.
    let bare_test = "#[test]\nfn a() { Rc::new(1); }\n";
    assert_eq!(lines("Rc", bare_test, true), [2]);
}

#[test]
fn a_whole_file_cfg_test_is_all_test_code() {
    let source = "#![cfg(test)]\nfn a() { Rc::new(1); }\n";
    assert_eq!(lines("Rc", source, true), Vec::<usize>::new());
    assert_eq!(lines("Rc", source, false), [2]);
}

#[test]
fn a_match_never_bridges_a_skipped_item() {
    // Если выбросить вырезанный элемент и склеить остаток, получится `std::env::var`: мост через
    // тестовый код подставил бы вхождение, которого в production-коде нет.
    let bridged = "std\n#[cfg(test)]\nfn skipped() {}\n::env::var\n";
    assert_eq!(lines("std::env::var", bridged, true), Vec::<usize>::new());
    assert_eq!(lines("std::env::var", bridged, false), Vec::<usize>::new());
    // Контроль: без вставки тот же путь находится.
    assert_eq!(lines("std::env::var", "std\n::env::var\n", true), [1]);
}

// --- сравнение: строже или равно ---

#[test]
fn a_contiguous_part_of_a_pattern_is_at_least_as_strict() {
    let full = pattern("std::env::var");
    for part in ["std::env::var", "env::var", "std::env", "env", "var", "::"] {
        assert!(pattern(part).is_part_of(&full), "{part}");
    }
    for other in [
        "std::env::var_os",
        "std::var",
        "env::var::x",
        "std::env::var::x",
        "Rc",
    ] {
        assert!(!pattern(other).is_part_of(&full), "{other}");
    }
    assert!(!full.is_part_of(&pattern("env::var")));
}
