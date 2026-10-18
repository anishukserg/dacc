//! Тесты частей меры `MarkerNear`: какие комментарии отдаёт лексер, в каких строках пометка и
//! какие пометки допустимы. Суждение по файлам — в `tests/marker_near.rs`.

use crate::lexer::lex;
use crate::marker::{check_marker, marker_lines};
use crate::{parse_rules, render_rules, Measure, MeasureBuf, Rule};

/// Комментарии текста как пары «строка начала — текст между ограничителями».
fn comments(text: &str) -> Vec<(usize, String)> {
    let (_, comments) = lex(text).expect("the sample lexes");
    comments
        .into_iter()
        .map(|c| (c.line, c.body.to_owned()))
        .collect()
}

// --- лексер отдаёт комментарии ---

#[test]
fn every_comment_form_is_returned_with_its_line_and_its_text_without_delimiters() {
    let text = "// line\n/// outer\n//! inner\n/* block */\n/** outer block */\n/*! inner block */\nfn a() {}\n";
    assert_eq!(
        comments(text),
        [
            (1, " line".to_owned()),
            (2, "/ outer".to_owned()),
            (3, "! inner".to_owned()),
            (4, " block ".to_owned()),
            (5, "* outer block ".to_owned()),
            (6, "! inner block ".to_owned()),
        ]
    );
}

#[test]
fn a_block_comment_keeps_its_newlines_and_nesting_and_starts_on_its_first_line() {
    let text = "fn a() {}\n/* one\n   /* two */\n   three */\nfn b() {}\n// last";
    assert_eq!(
        comments(text),
        [
            (2, " one\n   /* two */\n   three ".to_owned()),
            (6, " last".to_owned()),
        ]
    );
}

#[test]
fn degenerate_comments_have_an_empty_text() {
    assert_eq!(
        comments("/**/\n//\n"),
        [(1, String::new()), (2, String::new())]
    );
}

/// Литералы комментариев не дают: `//` и `/*` в строке — текст строки.
#[test]
fn comment_delimiters_inside_literals_are_not_comments() {
    let text =
        "let a = \"// no\";\nlet b = r#\"/* no */\"#;\nlet c = '/'; // yes\nlet d = b\"//\";\n";
    assert_eq!(comments(text), [(3, " yes".to_owned())]);
}

#[test]
fn an_unterminated_block_comment_is_still_an_error() {
    assert!(lex("fn a() {}\n/* open\n").is_err());
}

// --- строки пометки ---

fn marker_in(text: &str, marker: &str) -> Vec<usize> {
    let (_, comments) = lex(text).expect("the sample lexes");
    marker_lines(&comments, marker)
}

#[test]
fn the_marker_is_found_in_comments_only() {
    let text = "// SAFETY: a\nlet s = \"SAFETY: b\";\n/* SAFETY: c */\n#[doc = \"SAFETY: d\"]\nfn f() {} // SAFETY: e\n";
    assert_eq!(marker_in(text, "SAFETY:"), [1, 3, 5]);
}

/// Строка пометки в блочном комментарии — строка, где пометка стоит, а не где комментарий начался.
#[test]
fn a_marker_in_a_block_comment_is_placed_on_its_own_line() {
    let text = "/* first\n   second SAFETY: x\n   third */\n";
    assert_eq!(marker_in(text, "SAFETY:"), [2]);
    let text = "/* SAFETY: a\n   SAFETY: b */\n";
    assert_eq!(marker_in(text, "SAFETY:"), [1, 2]);
}

#[test]
fn a_repeated_marker_in_one_line_is_one_line() {
    assert_eq!(marker_in("// SAFETY: a SAFETY: b\n", "SAFETY:"), [1]);
    assert_eq!(
        marker_in("// SAFETY: a\n/* SAFETY: b */ // SAFETY: c\n", "SAFETY:"),
        [1, 2]
    );
}

/// Пометка сравнивается с текстом без ограничителей: сами ограничители в неё не входят.
#[test]
fn the_delimiters_are_not_part_of_the_compared_text() {
    assert!(marker_in("// SAFETY: a\n", "// SAFETY:").is_empty());
    assert!(marker_in("/* SAFETY: a */\n", "/*").is_empty());
    assert_eq!(marker_in("/// SAFETY: a\n", "SAFETY:"), [1]);
}

#[test]
fn a_marker_is_case_and_space_sensitive() {
    for marker in ["safety:", "SAFETY :", "SAFETY:  x", "SAFETY;"] {
        assert!(marker_in("// SAFETY: x\n", marker).is_empty(), "{marker}");
    }
    assert_eq!(marker_in("// SAFETY: x\n", "SAFETY: x"), [1]);
}

// --- допустимая пометка ---

#[test]
fn a_plain_word_or_phrase_is_a_valid_marker() {
    for marker in [
        "SAFETY:",
        "JUSTIFIED",
        "WAL-APPEND-IGNORE-JUSTIFIED",
        "see ADR-2026-068",
        "Обоснование:",
        "x",
        "a=b",
        "https://x.test",
        "a // b",
        "a /* b",
    ] {
        assert_eq!(check_marker(marker), Ok(()), "{marker}");
    }
}

#[test]
fn an_empty_or_blank_marker_is_refused() {
    for marker in ["", " ", "   ", "\u{a0}"] {
        let err = check_marker(marker).expect_err(marker);
        assert!(err.contains("empty"), "{marker:?}: {err}");
    }
}

#[test]
fn a_marker_with_a_control_character_is_refused() {
    for marker in ["a\nb", "a\tb", "a\rb", "\u{7}", "a\u{0}b"] {
        let err = check_marker(marker).expect_err(marker);
        assert!(err.contains("control character"), "{marker:?}: {err}");
    }
}

/// Ограничители не входят в сравниваемый текст, поэтому пометка, что с них начинается или ими
/// кончается, никогда не находилась бы; отказ говорит об этом и подсказывает, что написать.
#[test]
fn a_marker_that_starts_or_ends_with_a_comment_delimiter_is_refused() {
    for marker in [
        "// SAFETY:",
        "/* SAFETY:",
        "SAFETY: */",
        "  // SAFETY:",
        "///",
        "x */ ",
    ] {
        let err = check_marker(marker).expect_err(marker);
        assert!(err.contains("delimiter"), "{marker:?}: {err}");
        assert!(err.contains("without them"), "{marker:?}: {err}");
    }
}

// --- мера в проекции dacc.rules ---

/// Мера с пометкой `Copy`, строится в `const` и разбирается в тот же `MeasureBuf`.
#[test]
fn the_registry_form_is_copy_and_const_and_parses_to_the_owned_form() {
    fn copy<T: Copy>(_: T) {}
    const M: Measure = Measure::MarkerNear {
        pattern: "unsafe {",
        marker: "SAFETY:",
        window: 2,
        scope: &["src/**"],
        production_only: true,
    };
    const MK: &str = M.kind();
    assert_eq!(MK, "marker-near");
    assert_eq!(
        M.to_buf(),
        Ok(MeasureBuf::MarkerNear {
            pattern: "unsafe {".to_owned(),
            marker: "SAFETY:".to_owned(),
            window: 2,
            scope: vec!["src/**".to_owned()],
            production_only: true,
        })
    );
    copy(M);
}

/// Параметры принимаются в любом порядке, а негодные отвергаются строго, как у остальных мер.
#[test]
fn marker_parameters_come_in_any_order_and_malformed_ones_are_rejected() {
    assert_eq!(
        MeasureBuf::parse(
            "marker-near",
            "window=2,production_only=true,scope=src/**,marker=SAFETY:,pattern=unsafe {"
        ),
        Measure::MarkerNear {
            pattern: "unsafe {",
            marker: "SAFETY:",
            window: 2,
            scope: &["src/**"],
            production_only: true,
        }
        .to_buf()
    );
    for params in [
        "",
        "pattern=Rc,marker=X,scope=src/**,production_only=true",
        "pattern=Rc,marker=X,window=-1,scope=src/**,production_only=true",
        "pattern=Rc,marker=X,window=02,scope=src/**,production_only=true",
        "pattern=Rc,marker=X,window=two,scope=src/**,production_only=true",
        "pattern=Rc,marker=X,window=2,scope=src/**,production_only=1",
        "pattern=Rc,marker=X,marker=Y,window=2,scope=src/**,production_only=true",
        "pattern=Rc,marker=X,window=2,scope=src/**,production_only=true,x=1",
    ] {
        assert!(
            MeasureBuf::parse("marker-near", params).is_err(),
            "{params}"
        );
    }
}

/// Негодная пометка, шаблон или область отвергаются там же, где разбирается проекция, и ошибка
/// называет параметр.
#[test]
fn a_bad_marker_is_refused_by_name() {
    let with = |pattern: &str, marker: &str, scope: &str| {
        MeasureBuf::parse(
            "marker-near",
            &format!(
                "pattern={pattern},marker={marker},window=2,scope={scope},production_only=true"
            ),
        )
    };
    assert!(with("unsafe {", "SAFETY:", "src/**").is_ok());
    for (pattern, marker, scope, reason) in [
        ("unsafe {", "", "src/**", "parameter `marker`"),
        ("unsafe {", "  ", "src/**", "parameter `marker`"),
        ("unsafe {", "// SAFETY:", "src/**", "parameter `marker`"),
        ("unsafe {", "SAFETY: */", "src/**", "parameter `marker`"),
        ("unsafe {", "a\\nb", "src/**", "parameter `marker`"),
        ("", "SAFETY:", "src/**", "parameter `pattern`"),
        ("// unsafe", "SAFETY:", "src/**", "parameter `pattern`"),
        ("unsafe {", "SAFETY:", "", "parameter `scope`"),
        ("unsafe {", "SAFETY:", "!src/**", "no include glob"),
    ] {
        let err = with(pattern, marker, scope).expect_err(&format!("{pattern} {marker} {scope}"));
        assert!(err.contains(reason), "{pattern} {marker} {scope}: {err}");
    }
}

/// Пометка с запятой, точкой с запятой и обратной чертой остаётся одним значением в одной строке
/// TSV и читается обратно той же.
#[test]
fn an_escaped_marker_keeps_the_projection_one_line_per_rule() {
    let rules = vec![Rule {
        id: "r-odd".to_owned(),
        measure: MeasureBuf::MarkerNear {
            pattern: "unsafe {".to_owned(),
            marker: "a,b;c\\d".to_owned(),
            window: 0,
            scope: vec!["src/**".to_owned()],
            production_only: false,
        },
    }];
    let text = render_rules(&rules);
    assert_eq!(text.lines().count(), 2, "{text:?}");
    assert_eq!(text.lines().nth(1).map(|l| l.split('\t').count()), Some(3));
    assert!(text.contains("marker=a\\,b\\;c\\\\d,"), "{text:?}");
    assert_eq!(parse_rules(&text), Ok(rules));
}
