//! Атом шаблона на крейтах-фикстурах (решение 70, работа w-pattern-string-literal): строка в
//! кавычках в мерах `ForbiddenPattern`, `MarkerNear` и `PatternInventory`; `production_only`;
//! проекция `dacc.rules` со значениями, у которых есть что экранировать; отказы с названной
//! причиной; ручка храповика на правиле целиком.
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 5 мест на 2026-12-15")]
#![expect(
    clippy::needless_raw_string_hashes,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]

use dacc_rules::{parse_rules, render_rules, AllowEntry, MeasureBuf, Rule};

#[path = "support/fixture.rs"]
mod fixture;
use fixture::Fixture;

const ACTION: &str = "fix the violation or record known debt";

fn forbidden(id: &str, pattern: &str, production_only: bool) -> Rule {
    Rule::new(
        id,
        MeasureBuf::ForbiddenPattern {
            pattern: pattern.to_owned(),
            scope: vec!["src/**".to_owned()],
            production_only,
        },
    )
}

fn marker(id: &str, pattern: &str, production_only: bool) -> Rule {
    Rule::new(
        id,
        MeasureBuf::MarkerNear {
            pattern: pattern.to_owned(),
            marker: "ENV:".to_owned(),
            window: 1,
            scope: vec!["src/**".to_owned()],
            production_only,
        },
    )
}

fn inventory(id: &str, pattern: &str, mode: &str, production_only: bool) -> Rule {
    Rule::new(
        id,
        MeasureBuf::PatternInventory {
            pattern: pattern.to_owned(),
            scope: vec!["src/**".to_owned()],
            production_only,
            mode: mode.to_owned(),
        },
    )
}

fn pin(rule: &str, path: &str, count: usize) -> AllowEntry {
    AllowEntry {
        rule: rule.to_owned(),
        path: path.to_owned(),
        measure: count,
        discharge: "w-pin".to_owned(),
    }
}

/// Файл с вызовами, у которых первый аргумент — строка: ловятся строки 2, 3 и 5.
const CALLS: &str = "pub fn f() {\n    var(\"PILOT_A_A\");\n    var(\"PILOT_A_B\");\n    var(\"OTHER_C\");\n    var(r#\"PILOT_A_\"D\"\"#);\n    var(b\"PILOT_A_E\");\n    var('A');\n    var();\n}\n";

// --- ForbiddenPattern ---

#[test]
fn a_forbidden_atom_is_judged_with_places_and_the_canonical_pattern() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file("src/a.rs", CALLS);
    let rule = forbidden("r-env", r#"( "PILOT_A_"*"#, false);
    let verdict = f.check(&[rule], &[]);
    assert_eq!(
        verdict.errors,
        [format!(
            "src/a.rs: r-env: pattern `(\"PILOT_A_\"*` forbidden at lines 2, 3, 5 — {ACTION}"
        )]
    );
}

#[test]
fn an_exact_atom_and_a_prefix_atom_differ_on_the_same_file() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file("src/a.rs", CALLS);
    let exact = f.check(&[forbidden("r-exact", r#"( "PILOT_A_A""#, false)], &[]);
    assert_eq!(
        exact.errors,
        [format!(
            "src/a.rs: r-exact: pattern `(\"PILOT_A_A\"` forbidden at line 2 — {ACTION}"
        )]
    );
    let folded = f.check(&[forbidden("r-fold", r#"( i"pilot_a_a""#, false)], &[]);
    assert_eq!(folded.errors.len(), 1, "{:?}", folded.errors);
    assert!(
        folded.errors[0].contains("at line 2"),
        "{:?}",
        folded.errors
    );
}

/// Атом с кавычкой внутри (`r#"PILOT_A_"D""#` в файле) ловится сырым атомом и атомом с экранировкой.
#[test]
fn an_atom_with_a_quote_inside_matches_in_the_raw_and_the_escaped_spelling() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file("src/a.rs", CALLS);
    for pattern in [
        r###"( r#"PILOT_A_"D""#"###,
        r#"( "PILOT_A_\"D\"""#,
        r#"( "PILOT_A_\u{22}D\u{22}""#,
    ] {
        let verdict = f.check(&[forbidden("r-quote", pattern, false)], &[]);
        assert_eq!(verdict.errors.len(), 1, "{pattern}: {:?}", verdict.errors);
        assert!(
            verdict.errors[0].contains("at line 5"),
            "{pattern}: {:?}",
            verdict.errors
        );
    }
}

/// Байтовые и C-строки и символы атом не ловит, и шаблон без атома не ловит строку.
#[test]
fn byte_strings_and_chars_are_not_matched_and_a_pattern_without_an_atom_ignores_strings() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file("src/a.rs", CALLS);
    for pattern in [r#"( "PILOT_A_E""#, r#"( "A""#, r#"( i"a""#] {
        let verdict = f.check(&[forbidden("r-bytes", pattern, false)], &[]);
        assert!(verdict.errors.is_empty(), "{pattern}: {:?}", verdict.errors);
    }
    let verdict = f.check(&[forbidden("r-empty-call", "var ( )", false)], &[]);
    assert_eq!(verdict.errors.len(), 1, "{:?}", verdict.errors);
    assert!(
        verdict.errors[0].contains("at line 8"),
        "{:?}",
        verdict.errors
    );
}

#[test]
fn known_debt_counts_occurrences_of_an_atom_pattern() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file("src/a.rs", CALLS);
    let rule = forbidden("r-env", r#"( "PILOT_A_"*"#, false);
    let debt = |count| {
        vec![AllowEntry {
            rule: "r-env".to_owned(),
            path: "src/a.rs".to_owned(),
            measure: count,
            discharge: "w-env".to_owned(),
        }]
    };
    assert!(f.check(std::slice::from_ref(&rule), &debt(3)).is_ok());
    let more = f.check(std::slice::from_ref(&rule), &debt(2));
    assert_eq!(more.errors.len(), 1, "{:?}", more.errors);
    let stale = f.check(std::slice::from_ref(&rule), &debt(4));
    assert_eq!(stale.errors.len(), 1, "{:?}", stale.errors);
}

#[test]
fn production_only_leaves_test_code_out_for_an_atom_pattern() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file(
        "src/a.rs",
        "pub fn f() { var(\"PILOT_A_A\"); }\n#[cfg(test)]\nmod tests {\n    fn t() { var(\"PILOT_A_B\"); }\n}\npub fn g() { var(\"PILOT_A_C\"); }\n",
    );
    f.file("tests/it.rs", "fn it() { var(\"PILOT_A_D\"); }\n");
    f.file("src/tests.rs", "fn t() { var(\"PILOT_A_E\"); }\n");
    let production = f.check(&[forbidden("r-env", r#"( "PILOT_A_"*"#, true)], &[]);
    assert_eq!(
        production.errors,
        [format!(
            "src/a.rs: r-env: pattern `(\"PILOT_A_\"*` forbidden at lines 1, 6 — {ACTION}"
        )]
    );
    // Без `production_only` ловится и тестовый модуль, и тестовый файл внутри области.
    let everything = f.check(&[forbidden("r-env", r#"( "PILOT_A_"*"#, false)], &[]);
    assert_eq!(everything.errors.len(), 2, "{:?}", everything.errors);
    assert!(
        everything.errors[0].contains("src/a.rs") && everything.errors[0].contains("lines 1, 4, 6"),
        "{:?}",
        everything.errors
    );
    assert!(
        everything.errors[1].starts_with("src/tests.rs"),
        "{:?}",
        everything.errors
    );
}

// --- MarkerNear ---

#[test]
fn a_marker_near_an_atom_is_looked_for_in_comments_only() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file(
        "src/a.rs",
        "pub fn f() {\n    // ENV: documented\n    var(\"PILOT_A_A\");\n    let _ = 1;\n    let _ = 2;\n    var(\"PILOT_A_B\");\n    let s = \"ENV:\"; var(\"PILOT_A_C\");\n}\n",
    );
    let verdict = f.check(&[marker("r-marked", r#"var ( "PILOT_A_"*"#, true)], &[]);
    assert_eq!(
        verdict.errors,
        [format!(
            "src/a.rs: r-marked: pattern `var(\"PILOT_A_\"*` without marker `ENV:` within 1 line at lines 6, 7 — {ACTION}"
        )]
    );
}

// --- PatternInventory ---

#[test]
fn an_inventory_pins_the_number_of_atom_occurrences_per_file() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file("src/a.rs", CALLS);
    let rule = inventory("r-pinned", r#"( "PILOT_A_"*"#, "exact", false);
    assert!(f
        .check(
            std::slice::from_ref(&rule),
            &[pin("r-pinned", "src/a.rs", 3)]
        )
        .is_ok());
    let off = f.check(
        std::slice::from_ref(&rule),
        &[pin("r-pinned", "src/a.rs", 2)],
    );
    assert_eq!(off.errors.len(), 1, "{:?}", off.errors);
    let unpinned = f.check(std::slice::from_ref(&rule), &[]);
    assert_eq!(unpinned.errors.len(), 1, "{:?}", unpinned.errors);
}

// --- проекция ---

/// Значение с запятой, точкой с запятой, обратной чертой, табуляцией, кавычкой и `|`: проекция
/// экранирует то, что рвёт строку и параметры, и читается обратно в то же правило, а шаблон после
/// чтения ловит тот же литерал.
#[test]
fn the_projection_of_an_atom_with_awkward_characters_reads_back_to_the_same_rule() {
    // Три записи значения `a,b;c\d<TAB>e"f|g`: с экранировками, сырая и с настоящей табуляцией.
    let escaped = "\"a,b;c\\\\d\\te\\\"f|g\"";
    let raw = "r#\"a,b;c\\d\te\"f|g\"#";
    let tab = "\"a,b;c\\\\d\te\\\"f|g\"";
    for pattern in [escaped, raw, tab] {
        let rule = forbidden("r-awkward", pattern, true);
        assert_eq!(rule.validate(), Ok(()), "{pattern}");
        let text = render_rules(std::slice::from_ref(&rule));
        assert_eq!(text.lines().count(), 2, "one line per rule: {text:?}");
        let back = parse_rules(&text).unwrap_or_else(|e| panic!("{pattern}: {e}\n{text}"));
        assert_eq!(back, [rule], "{pattern}");
    }
    // Что ушло в проекцию: каждый из шести символов экранирован один раз.
    let rendered = render_rules(&[forbidden("r-awkward", escaped, true)]);
    assert!(
        rendered.contains(r#"pattern="a\,b\;c\\\\d\\te\\"f|g",scope=src/**"#),
        "{rendered}"
    );
    let rendered_tab = render_rules(&[forbidden("r-awkward", tab, true)]);
    assert!(
        rendered_tab.contains("pattern=\"a\\,b\\;c\\\\\\\\d\\te\\\\\"f|g\","),
        "{rendered_tab}"
    );
}

#[test]
fn a_rule_read_back_from_the_projection_judges_the_same_places() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file(
        "src/a.rs",
        "pub fn f() {\n    var(\"a,b;c\\\\d\\te\\\"f|g\");\n    var(\"a,b\");\n    var(r#\"a,b;c\\d\\te\"f|g\"#);\n}\n",
    );
    let rule = forbidden("r-awkward", r#"( "a,b;c\\d\te\"f|g""#, true);
    let direct = f.check(std::slice::from_ref(&rule), &[]);
    let back = parse_rules(&render_rules(&[rule])).expect("the projection reads");
    let projected = f.check(&back, &[]);
    assert_eq!(direct.errors, projected.errors);
    assert_eq!(direct.errors.len(), 1, "{:?}", direct.errors);
    // Файл: строки 2 (обычная строка с экранировками) и 4 (сырая: `\\` — две черты, `\t` — не табуляция).
    assert!(
        direct.errors[0].contains("at line 2"),
        "{:?}",
        direct.errors
    );
}

// --- отказы ---

#[test]
fn a_rule_with_a_bad_atom_is_refused_by_validate_with_the_reason() {
    for (pattern, reason) in [
        (r#"b"x""#, "literal"),
        (r#"x"a""#, "identifier"),
        (r#"ir"a""#, "identifier"),
        (r#"""*"#, "empty"),
        (r#"i"""#, "empty"),
        (r#""a\q""#, "escape"),
        (r#""a" | r"a""#, "twice"),
        (r#"a // "b""#, "comment"),
        (r#""open"#, "unterminated"),
    ] {
        let err = forbidden("r-bad", pattern, false)
            .validate()
            .expect_err(pattern);
        assert!(err.contains(reason), "{pattern}: {err}");
        assert!(err.contains("pattern"), "{pattern}: {err}");
    }
    // Контроль: комментарная подстрока внутри атома не мешает.
    assert_eq!(
        forbidden("r-url", r#""https://example.org/*""#, false).validate(),
        Ok(())
    );
}

/// Атрибут `RequiredAttr` атомов не берёт, как и раньше литералов.
#[test]
fn a_required_attribute_with_a_string_is_refused_as_before() {
    for attr in [
        r#"#![doc = "x"]"#,
        r##"#![doc = r"x"]"##,
        r#"#![doc = i"x"]"#,
    ] {
        let rule = Rule::new(
            "r-attr",
            MeasureBuf::RequiredAttr {
                attr: attr.to_owned(),
            },
        );
        let err = rule.validate().expect_err(attr);
        assert!(
            err.contains("attribute holds a literal — a literal has no content in the token stream and cannot be matched"),
            "{attr}: {err}"
        );
    }
}

// --- ручка храповика на правиле целиком ---

#[test]
fn the_loosening_of_a_rule_with_atoms_names_the_pair() {
    let tight = forbidden("r-env", r#"( "PILOT_A_"*"#, true);
    let looser = forbidden("r-env", r#"( "PILOT_A_X""#, true);
    assert!(tight.loosened_by(&tight.clone()).is_empty());
    // Строже или равно: короче начало, добавленный независимый вариант.
    assert!(tight
        .loosened_by(&forbidden("r-env", r#"( "PILOT"*"#, true))
        .is_empty());
    assert!(tight
        .loosened_by(&forbidden(
            "r-env",
            r#"( "PILOT_A_"* | , "PILOT_A_"*"#,
            true
        ))
        .is_empty());
    let knobs = tight.loosened_by(&looser);
    assert_eq!(knobs.len(), 1, "{knobs:?}");
    assert_eq!(knobs[0].knob, "pattern changed");
    assert!(
        knobs[0]
            .detail
            .starts_with(r#"`("PILOT_A_"*` -> `("PILOT_A_X"`"#),
        "{}",
        knobs[0].detail
    );
    // Тот же шаблон, записанный иначе (сырая строка вместо обычной, лишние пробелы), ничего не стоит.
    let same = forbidden("r-env", r###"(   r#"PILOT_A_"#*"###, true);
    assert!(tight.loosened_by(&same).is_empty());
    assert!(same.loosened_by(&tight).is_empty());
}
