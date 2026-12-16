//! Края лексера production-строк: литералы, комментарии, формы `cfg(test)`.

use dacc_rules::{is_test_file, production_lines};

// --- литералы и комментарии скрывают `cfg(test)` ---

#[test]
fn cfg_test_inside_a_string_is_not_an_attribute() {
    let text = "const A: &str = \"#[cfg(test)]\nmod tests {\";\nfn a() {}\nfn b() {}\n";
    assert_eq!(production_lines(text).expect("text lexes"), 4);
}

#[test]
fn raw_strings_hide_attributes_and_quotes() {
    let text = "const A: &str = r#\"\n#[cfg(test)]\nmod t { \"quoted\" }\n\"#;\nfn a() {}\n";
    assert_eq!(production_lines(text).expect("text lexes"), 5);
    let two = "const A: &str = r##\"a \"# not the end #[cfg(test)] \"##;\nfn a() {}\n";
    assert_eq!(production_lines(two).expect("text lexes"), 2);
}

#[test]
fn byte_c_and_raw_byte_strings_are_literals() {
    let text = "const A: &[u8] = b\"#[cfg(test)] {\";\nconst B: &[u8] = br#\"#[cfg(test)] {\"#;\n\
                const C: &std::ffi::CStr = c\"{\";\nconst D: u8 = b'{';\nfn a() {}\n";
    assert_eq!(production_lines(text).expect("text lexes"), 5);
}

#[test]
fn comments_hide_attributes_and_braces() {
    let text = "// #[cfg(test)] mod t {\n/* #[cfg(test)]\n   mod t { */\nfn a() {}\n";
    assert_eq!(production_lines(text).expect("text lexes"), 4);
    let doc = "/// #[cfg(test)]\n//! mod t {\nfn a() {}\n";
    assert_eq!(production_lines(doc).expect("text lexes"), 3);
}

#[test]
fn nested_block_comments_close_at_the_outer_end() {
    let text = "/* a /* b */ #[cfg(test)] mod t { */\nfn a() {}\n#[cfg(test)]\nmod t {\n}\n";
    assert_eq!(production_lines(text).expect("text lexes"), 2);
    production_lines("/* a /* b */ still open").unwrap_err();
}

#[test]
fn char_literals_and_lifetimes_do_not_confuse_the_lexer() {
    let text = "fn a<'a>(x: &'a str) -> char { '{' }\nfn b() -> char { '\\'' }\n\
                fn c() -> char { '\"' }\nfn d() -> char { '}' }\nfn e() -> char { 'é' }\n\
                fn f() { 'outer: loop { break 'outer; } }\n";
    assert_eq!(production_lines(text).expect("text lexes"), 6);
}

#[test]
fn string_escapes_and_line_continuations() {
    let text = "const A: &str = \"say \\\"#[cfg(test)]\\\" \\\n   mod t {\";\nfn a() {}\n";
    assert_eq!(production_lines(text).expect("text lexes"), 3);
}

#[test]
fn raw_identifiers_are_identifiers() {
    let text = "fn r#fn() {}\nstruct S { r#type: u8 }\n#[cfg(test)]\nmod t {\n}\n";
    assert_eq!(production_lines(text).expect("text lexes"), 2);
}

#[test]
fn shebang_and_bom_are_tolerated() {
    assert_eq!(
        production_lines("#!/usr/bin/env run\nfn a() {}\n").expect("text lexes"),
        2
    );
    assert_eq!(
        production_lines("\u{feff}fn a() {}\n").expect("text lexes"),
        1
    );
}

// --- формы cfg(test) ---

#[test]
fn cfg_test_on_a_struct_field_does_not_swallow_the_rest() {
    // Эталонная ошибка пилота: атрибут на поле не должен съедать остаток файла.
    let text = "struct S {\n    a: u8,\n    #[cfg(test)]\n    b: u8,\n    c: HashMap<u8, u8>,\n}\n\
                fn rest() {}\nfn more() {}\n";
    let total = text.lines().count();
    assert_eq!(production_lines(text).expect("text lexes"), total - 2);
}

#[test]
fn cfg_test_on_the_last_field_without_comma() {
    let text = "struct S {\n    a: u8,\n    #[cfg(test)]\n    b: u8\n}\nfn rest() {}\n";
    assert_eq!(production_lines(text).expect("text lexes"), 4);
}

#[test]
fn cfg_test_on_variants_arms_and_statements() {
    let text = "enum E {\n    A,\n    #[cfg(test)]\n    B(u8, u8),\n    C,\n}\n\
                fn f(x: u8) -> u8 {\n    #[cfg(test)]\n    let t = 1;\n    match x {\n        \
                #[cfg(test)]\n        1 => {\n            0\n        }\n        _ => 2,\n    }\n}\n";
    // Вырезаны: строки 3-4 (вариант), 8-9 (let), 11-14 (ветка с блоком).
    assert_eq!(
        production_lines(text).expect("text lexes"),
        text.lines().count() - 2 - 2 - 4
    );
}

#[test]
fn cfg_test_on_items_of_every_shape() {
    let text = "#[cfg(test)]\nuse helper::x;\n#[cfg(test)]\nconst A: u8 = 1;\n\
                #[cfg(test)]\nstatic B: [u8; 2] = [0; 2];\n#[cfg(test)]\ntype T = u8;\n\
                #[cfg(test)]\nstruct U(u8);\n#[cfg(test)]\nstruct V { a: u8 }\n\
                #[cfg(test)]\nfn f() {\n    let x = 1;\n}\n#[cfg(test)]\nimpl V {\n    fn g() {}\n}\n\
                #[cfg(test)]\nmacro_rules! m {\n    () => {};\n}\n#[cfg(test)]\nm!(a);\n\
                #[cfg(test)]\nextern \"C\" {\n    fn c();\n}\nfn keep() {}\n";
    assert_eq!(production_lines(text).expect("text lexes"), 1);
}

#[test]
fn cfg_test_item_keeps_its_stacked_attributes_together() {
    let text =
        "#[derive(Debug)]\n#[cfg(test)]\n#[allow(dead_code)]\npub(crate) struct S;\nfn a() {}\n";
    assert_eq!(production_lines(text).expect("text lexes"), 1);
}

#[test]
fn cfg_test_with_a_const_initializer_block_stops_at_the_semicolon() {
    let text = "#[cfg(test)]\nconst A: S = S {\n    a: 1,\n};\nfn keep() {}\n";
    assert_eq!(production_lines(text).expect("text lexes"), 1);
}

#[test]
fn cfg_all_test_is_test_and_cfg_any_test_is_production() {
    let all = "#[cfg(all(test, feature = \"x\"))]\nmod t {\n    fn a() {}\n}\nfn k() {}\n";
    assert_eq!(production_lines(all).expect("text lexes"), 1);
    let nested = "#[cfg(all(unix, all(test, x)))]\nfn t() {\n}\nfn k() {}\n";
    assert_eq!(production_lines(nested).expect("text lexes"), 1);
    let any = "#[cfg(any(test, feature = \"x\"))]\nmod t {\n    fn a() {}\n}\nfn k() {}\n";
    assert_eq!(production_lines(any).expect("text lexes"), 5);
    let any_all_test = "#[cfg(any(test, all(test, y)))]\nfn t() {\n}\nfn k() {}\n";
    assert_eq!(production_lines(any_all_test).expect("text lexes"), 1);
    let not = "#[cfg(not(test))]\nfn a() {\n}\n";
    assert_eq!(production_lines(not).expect("text lexes"), 3);
    let other = "#[cfg(unix)]\nfn a() {\n}\n#[cfg_attr(test, derive(Debug))]\nstruct S;\n#[test]\nfn t() {\n}\n";
    assert_eq!(production_lines(other).expect("text lexes"), 8);
}

#[test]
fn cfg_test_inside_other_items_is_found_at_any_depth() {
    let text = "impl S {\n    fn a() {}\n    #[cfg(test)]\n    fn t() {\n        x();\n    }\n}\n\
                mod m {\n    #[cfg(test)]\n    mod tests {\n    }\n}\n";
    assert_eq!(production_lines(text).expect("text lexes"), 12 - 4 - 3);
}

#[test]
fn inner_cfg_test_makes_the_whole_file_test() {
    let text = "//! doc\n#![cfg(test)]\nfn a() {}\nfn b() {}\n";
    assert_eq!(production_lines(text).expect("text lexes"), 0);
    assert!(is_test_file("src/helpers.rs", text));
    let all = "#![cfg(all(test, unix))]\nfn a() {}\n";
    assert_eq!(production_lines(all).expect("text lexes"), 0);
    let any = "#![cfg(any(test, unix))]\nfn a() {}\n";
    assert_eq!(production_lines(any).expect("text lexes"), 2);
}

#[test]
fn inner_cfg_test_in_a_nested_module_is_conservatively_production() {
    let text = "mod m {\n    #![cfg(test)]\n    fn a() {}\n}\n";
    assert_eq!(production_lines(text).expect("text lexes"), 4);
}

#[test]
fn production_code_sharing_a_line_with_a_test_item_keeps_the_line() {
    let text = "fn a() {} #[cfg(test)] fn t() {}\nfn k() {}\n";
    assert_eq!(production_lines(text).expect("text lexes"), 2);
    let tail = "#[cfg(test)]\nmod t {\n} fn after() {}\n";
    assert_eq!(production_lines(tail).expect("text lexes"), 1);
}

#[test]
fn unknown_forms_at_file_level_cut_only_the_attribute() {
    // `cfg(test)` на непонятном верхнем уровне не вырезает остаток файла.
    let text = "#[cfg(test)]\n{ weird }\nfn a() {}\nfn b() {}\n";
    assert!(production_lines(text).expect("text lexes") >= 3);
}

#[test]
fn test_attribute_alone_does_not_cut_production() {
    // `#[test]` без `cfg(test)` — не признак: считается production.
    let text = "#[test]\nfn t() {\n}\n";
    assert_eq!(production_lines(text).expect("text lexes"), 3);
}
