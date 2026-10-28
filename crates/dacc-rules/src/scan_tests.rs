//! Модульные тесты: проекция `dacc.allow`, тестовые файлы по пути и тексту и основы лексера.

use crate::scan::analyze;
use crate::{
    is_test_file, parse_allow, production_lines, render_allow, AllowEntry, PROJECTION_HEADER,
};

// --- проекция dacc.allow ---

fn entry(rule: &str, path: &str, measure: usize, discharge: &str) -> AllowEntry {
    AllowEntry {
        rule: rule.to_owned(),
        path: path.to_owned(),
        measure,
        discharge: discharge.to_owned(),
    }
}

#[test]
fn allow_renders_the_spec_example_and_round_trips() {
    let entries = vec![
        entry("r-file-size", "src/gate.rs", 1148, "w-split-gate"),
        entry("r-file-size", "src/legacy.rs", 2300, "debt:TD-2026-0859"),
    ];
    let text = render_allow(&entries);
    assert_eq!(
        text,
        format!(
            "{PROJECTION_HEADER}\nr-file-size\tsrc/gate.rs\t1148\tw-split-gate\n\
             r-file-size\tsrc/legacy.rs\t2300\tdebt:TD-2026-0859\n"
        )
    );
    assert_eq!(parse_allow(&text), Ok(entries));
    assert_eq!(parse_allow(&render_allow(&[])), Ok(Vec::new()));
}

#[test]
fn allow_rejects_bad_lines() {
    for (text, needle) in [
        ("r-a\tsrc/a.rs\t1\n", "expected 4"),
        ("r-a\tsrc/a.rs\t1\tw-x\textra\n", "expected 4"),
        ("r-a\tsrc/a.rs\tmany\tw-x\n", "canonical number"),
        ("r-a\tsrc/a.rs\t007\tw-x\n", "canonical number"),
        ("r-a\tsrc/a.rs\t-1\tw-x\n", "canonical number"),
        ("r-a\t\t1\tw-x\n", "invalid path"),
        ("r-a\t/abs.rs\t1\tw-x\n", "invalid path"),
        ("r-a\tsrc/../a.rs\t1\tw-x\n", "invalid path"),
        ("r-a\tsrc\\a.rs\t1\tw-x\n", "invalid path"),
        ("r-a\tsrc/a b.rs\t1\tw-x\n", "invalid path"),
        ("r-a\tsrc/a.rs\t1\t\n", "invalid discharge"),
        ("r-a\tsrc/a.rs\t1\tw x\n", "invalid discharge"),
        ("\tsrc/a.rs\t1\tw-x\n", "invalid rule id"),
    ] {
        let err = parse_allow(text).expect_err(text);
        assert!(err.contains(needle), "{text:?}: {err}");
    }
}

// --- is_test_file ---

#[test]
fn test_files_by_path() {
    for path in [
        "tests/a.rs",
        "tests/common/mod.rs",
        "src/tests/x.rs",
        "src/tests.rs",
        "src/work_new_tests.rs",
        "src\\tests\\a.rs",
    ] {
        assert!(is_test_file(path, "fn a() {}"), "{path}");
    }
    for path in [
        "src/lib.rs",
        "src/contests.rs",
        "src/latests.rs",
        "src/testsuite/a.rs",
    ] {
        assert!(!is_test_file(path, "fn a() {}"), "{path}");
    }
}

#[test]
fn test_files_by_inner_cfg_test() {
    assert!(is_test_file("src/helpers.rs", "#![cfg(test)]\nfn a() {}\n"));
    assert!(is_test_file(
        "src/helpers.rs",
        "// c\n#![allow(x)]\n#![cfg(test)]\n"
    ));
    assert!(!is_test_file("src/helpers.rs", "#![cfg(not(test))]\n"));
    assert!(!is_test_file(
        "src/helpers.rs",
        "#![cfg(any(test, unix))]\n"
    ));
    assert!(!is_test_file(
        "src/helpers.rs",
        "fn a() { }\n// #![cfg(test)]\n"
    ));
    // Неразбираемый текст тестовым не считается.
    assert!(!is_test_file("src/helpers.rs", "#![cfg(test)]\n\"open"));
}

// --- лексер: основы ---

#[test]
fn plain_file_counts_all_physical_lines() {
    let text = "fn a() {}\n\nfn b() {}\n";
    assert_eq!(production_lines(text), Ok(text.lines().count()));
    assert_eq!(production_lines(""), Ok(0));
    assert_eq!(production_lines("fn a() {}"), Ok(1));
}

#[test]
fn inline_test_module_is_excluded_and_counted() {
    let text = "fn a() {}\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {}\n}\nfn b() {}\n";
    assert_eq!(production_lines(text), Ok(2));
    let a = analyze(text).unwrap();
    assert_eq!((a.total, a.production, a.inline_test_mods), (7, 2, 1));
}

#[test]
fn out_of_line_test_module_is_not_inline() {
    let text = "#[cfg(test)]\nmod tests;\nfn a() {}\n";
    let a = analyze(text).unwrap();
    assert_eq!((a.production, a.inline_test_mods), (1, 0));
}

#[test]
fn unterminated_input_is_an_error() {
    for text in [
        "fn a() { \"open",
        "/* open",
        "r#\"open\"",
        "fn a() {",
        "}",
        "fn a(]",
    ] {
        assert!(production_lines(text).is_err(), "{text:?}");
    }
}

#[test]
fn pub_mods_are_counted_at_top_level_only() {
    let text = "pub mod a;\npub(crate) mod b;\nmod c;\npub mod d {\n    pub mod e;\n}\n\
                #[cfg(test)]\npub mod f;\n";
    assert_eq!(analyze(text).unwrap().pub_mods, 2);
}

// --- cfg(test) на выражении-операторе ---

#[test]
fn cfg_test_on_if_statement_covers_only_the_if() {
    // Минимальное воспроизведение пилота: `if` без `;`.
    let text = "fn f() {\n    #[cfg(test)]\n    if a { t(); }\n    p();\n}\n";
    assert_eq!(production_lines(text), Ok(3));
}

#[test]
fn cfg_test_on_if_else_covers_branches_and_not_the_next_statement() {
    let text = "fn f() {\n    #[cfg(test)]\n    if a { t(); } else { u(); }\n    p();\n}\n";
    assert_eq!(production_lines(text), Ok(3));
}

#[test]
fn cfg_test_on_match_statement_covers_only_the_match() {
    let text = "fn f() {\n    #[cfg(test)]\n    match a { _ => t() }\n    p();\n}\n";
    assert_eq!(production_lines(text), Ok(3));
}

#[test]
fn cfg_test_on_unsafe_block_statement_covers_only_the_block() {
    let text = "fn f() {\n    #[cfg(test)]\n    unsafe { t(); }\n    p();\n}\n";
    assert_eq!(production_lines(text), Ok(3));
}

#[test]
fn cfg_test_on_bare_block_statement_covers_only_the_block() {
    let text = "fn f() {\n    #[cfg(test)]\n    { t(); }\n    p();\n}\n";
    assert_eq!(production_lines(text), Ok(3));
}

#[test]
fn adversarial_review_cases() {
    // 1. else-if цепочка
    let else_if = "fn f() {\n    #[cfg(test)]\n    if a {\n        t();\n    } else if b {\n        u();\n    } else {\n        v();\n    }\n    p();\n}\n";
    assert_eq!(production_lines(else_if), Ok(3), "else-if chain");

    // 2. enum-варианты V { x: u8 } с запятой и без (последний перед })
    let enum_comma =
        "enum E {\n    A,\n    #[cfg(test)]\n    V {\n        x: u8,\n    },\n    B,\n}\n";
    assert_eq!(
        production_lines(enum_comma),
        Ok(4),
        "enum struct variant with comma"
    );

    let enum_last = "enum E {\n    A,\n    #[cfg(test)]\n    V {\n        x: u8,\n    }\n}\n";
    assert_eq!(
        production_lines(enum_last),
        Ok(3),
        "enum struct variant last without comma"
    );

    // 3. while / for / loop как операторы
    for kw in ["while a", "for x in a", "loop"] {
        let text = format!(
            "fn f() {{\n    #[cfg(test)]\n    {kw} {{\n        t();\n    }}\n    p();\n}}\n"
        );
        assert_eq!(production_lines(&text), Ok(3), "loop stmt: {kw}");
    }

    // 4. серия атрибутов
    let stacked = "fn f() {\n    #[cfg(test)]\n    #[allow(unused)]\n    if a {\n        t();\n    }\n    p();\n}\n";
    assert_eq!(production_lines(stacked), Ok(3), "stacked attrs on if");

    // 5. let x = Foo { .. }; и let x = if .. { } else { };
    let let_struct =
        "fn f() {\n    #[cfg(test)]\n    let x = Foo {\n        a: 1,\n    };\n    p();\n}\n";
    assert_eq!(production_lines(let_struct), Ok(3), "let x = Foo {{ .. }};");

    let let_if = "fn f() {\n    #[cfg(test)]\n    let x = if a {\n        1\n    } else {\n        2\n    };\n    p();\n}\n";
    assert_eq!(production_lines(let_if), Ok(3), "let x = if .. else ..;");

    // 6. match-arms с блоковыми и выраженческими телами
    let match_arms = "fn f(x: u8) -> u8 {\n    match x {\n        #[cfg(test)]\n        1 => {\n            t()\n        }\n        #[cfg(test)]\n        2 => u(),\n        _ => 0,\n    }\n}\n";
    assert_eq!(
        production_lines(match_arms),
        Ok(5),
        "match arms block and expr"
    );

    // 7. вложенные блоки и вложенный cfg(test)
    let nested = "fn f() {\n    #[cfg(test)]\n    if a {\n        if b {\n            t();\n        }\n    }\n    p();\n}\n";
    assert_eq!(production_lines(nested), Ok(3), "nested blocks");

    // 8. макро-операторы m!{..} и m!(..); и путевой a::m!{..}
    let macros = "fn f() {\n    #[cfg(test)]\n    m! {\n        t();\n    }\n    #[cfg(test)]\n    m!(\n        t()\n    );\n    #[cfg(test)]\n    a::m! {\n        t();\n    }\n    p();\n}\n";
    assert_eq!(production_lines(macros), Ok(3), "macro statements");

    // 9. формы на верхнем уровне файла (depth 0)
    let top = "#[cfg(test)]\nif a {\n    t();\n}\nfn p() {}\n";
    assert_eq!(
        production_lines(top),
        Ok(4),
        "top-level unknown form cuts only attr"
    );

    // 10. проверка is_test (production_only) для следующего оператора после if/match/block
    let parsed =
        crate::scan::parse_file("fn f() {\n    #[cfg(test)]\n    if a { t(); }\n    p();\n}\n")
            .unwrap();
    let p_idx = parsed
        .toks
        .iter()
        .position(|t| matches!(t.tok, crate::lexer::Tok::Ident("p")))
        .unwrap();
    let t_idx = parsed
        .toks
        .iter()
        .position(|t| matches!(t.tok, crate::lexer::Tok::Ident("t")))
        .unwrap();
    assert!(
        parsed.is_test(t_idx),
        "t() inside #[cfg(test)] if must be test"
    );
    assert!(
        !parsed.is_test(p_idx),
        "p() after #[cfg(test)] if must be production"
    );
}

#[test]
fn cfg_test_unit_continues_through_pattern_and_literal_blocks() {
    // if let с структурным паттерном: блок паттерна не кончает единицу.
    let if_let_struct =
        "fn f() {\n    #[cfg(test)]\n    if let S { a } = x {\n        t();\n    }\n    p();\n}\n";
    assert_eq!(
        production_lines(if_let_struct),
        Ok(3),
        "if let S {{ a }} = x {{ … }}"
    );
    // Ветка match со структурным паттерном: тело ветки вырезается.
    let arm_struct = "fn f(x: S) {\n    match x {\n        #[cfg(test)]\n        S { a } => {\n            t();\n        }\n        _ => {}\n    }\n}\n";
    assert_eq!(
        production_lines(arm_struct),
        Ok(5),
        "arm S {{ a }} => {{ … }}"
    );
    // let с деструктуризацией: хвост `= t();` вырезается.
    let let_destruct = "fn f() {\n    #[cfg(test)]\n    let S { a } =\n        t();\n    p();\n}\n";
    assert_eq!(production_lines(let_destruct), Ok(3), "let S {{ a }} = …;");
    // Структурный литерал с постфиксом: `.bar();` вырезается.
    let let_method = "fn f() {\n    #[cfg(test)]\n    let x = S {\n        a: 1,\n    }\n    .bar();\n    p();\n}\n";
    assert_eq!(production_lines(let_method), Ok(3), "S {{ … }}.bar();");
    // Постфикс `?` после блока: `?;` вырезается.
    let postfix = "fn f() {\n    #[cfg(test)]\n    unsafe { f() }?;\n    p();\n}\n";
    assert_eq!(production_lines(postfix), Ok(3), "unsafe {{ … }}?;");
}

#[test]
fn a_range_statement_after_a_test_block_stays_production() {
    for op in ["..x;", "..=x;", "..;"] {
        let text =
            format!("fn f() {{\n    #[cfg(test)]\n    if a {{ t(); }}\n    {op}\n    p();\n}}\n");
        assert_eq!(production_lines(&text), Ok(4), "range-оператор {op}");
    }
}

#[test]
fn a_postfix_after_a_test_block_still_belongs_to_it() {
    let method = "fn f() {\n    #[cfg(test)]\n    match a { _ => t() }.to_string();\n    p();\n}\n";
    assert_eq!(production_lines(method), Ok(3), ".метод на блоке");
    let field = "fn f() {\n    #[cfg(test)]\n    let x = S { a: t() }.b;\n    p();\n}\n";
    assert_eq!(production_lines(field), Ok(3), ".поле на блоке");
    let question = "fn f() {\n    #[cfg(test)]\n    unsafe { t() }?;\n    p();\n}\n";
    assert_eq!(production_lines(question), Ok(3), "? на блоке");
}

#[test]
fn a_block_range_operand_is_an_accepted_undercut() {
    // Граница: в `{ … }..{ … }` единица кончается на первом блоке, хвост диапазона
    // остаётся производственным. Недорез допустим принципом модуля.
    let text = "fn f() {\n    #[cfg(test)]\n    let r = { t(); 1 }..{ 5 };\n    p();\n}\n";
    assert_eq!(production_lines(text), Ok(4));
}
