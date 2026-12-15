//! Ограниченный разрыв `..N` на крейтах-фикстурах (решение 70, работа w-pattern-gap): разрыв в мерах
//! `ForbiddenPattern`, `MarkerNear` и `PatternInventory`; `production_only`; проекция `dacc.rules` и
//! обратно; отказы с названной причиной; ручка храповика на правиле целиком.
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(
    clippy::needless_raw_string_hashes,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]

use dacc_rules::{parse_rules, render_rules, AllowEntry, MeasureBuf, Rule};

#[path = "support/fixture.rs"]
mod fixture;
use fixture::Fixture;

const ACTION: &str = "fix the violation or record known debt";

/// Вызов, за которым в том же операторе идёт `.ok()`, с цепочкой между ними не длиннее двенадцати токенов.
const SWALLOW: &str = "load ( ) ..12 . ok ( )";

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

fn marker(id: &str, pattern: &str, window: usize) -> Rule {
    Rule::new(
        id,
        MeasureBuf::MarkerNear {
            pattern: pattern.to_owned(),
            marker: "OK:".to_owned(),
            window,
            scope: vec!["src/**".to_owned()],
            production_only: true,
        },
    )
}

fn inventory(id: &str, pattern: &str, mode: &str) -> Rule {
    Rule::new(
        id,
        MeasureBuf::PatternInventory {
            pattern: pattern.to_owned(),
            scope: vec!["src/**".to_owned()],
            production_only: true,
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

/// Строки 2, 3 и 6 — вхождения (цепочка в 0 и 8 токенов, оператор на нескольких строках); строка 5 —
/// `.ok()` в другом операторе, `;` разрыв не пересекает; строка 9 — цепочка в 13 токенов, на один
/// больше разрыва; строка 10 — `.ok()` в замыкании, на другой глубине: разрыв не кончается глубже, чем
/// начался.
const CALLS: &str = "pub fn f() {\n\
    let a = load().ok();\n\
    let b = load().map_err(|e| e).ok();\n\
    let c = load();\n\
    let d = c.ok();\n\
    let e = load()\n\
        .map_err(|e| e)\n\
        .ok();\n\
    let g = load().map_err(|e| a.b(c)).ok();\n\
    let h = load().map(|r| r.ok());\n\
}\n";

// --- ForbiddenPattern ---

#[test]
fn a_forbidden_gap_is_judged_with_the_first_line_of_each_occurrence_and_the_canonical_pattern() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file("src/a.rs", CALLS);
    let verdict = f.check(&[forbidden("r-swallow", SWALLOW, false)], &[]);
    assert_eq!(
        verdict.errors,
        [format!(
            "src/a.rs: r-swallow: pattern `load() ..12 .ok()` forbidden at lines 2, 3, 6 — {ACTION}"
        )]
    );
}

/// Цепочки в 0, 8 и 13 токенов: N = 7 видит первую, 8 — первые три вхождения, 13 — и четвёртое.
#[test]
fn the_size_of_the_gap_decides_which_chains_are_found() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file("src/a.rs", CALLS);
    let at = |pattern: &str| {
        f.check(&[forbidden("r-swallow", pattern, false)], &[])
            .errors
    };
    assert!(at("load ( ) ..7 . ok ( )")[0].ends_with(&format!("at line 2 — {ACTION}")));
    assert!(at("load ( ) ..8 . ok ( )")[0].ends_with(&format!("at lines 2, 3, 6 — {ACTION}")));
    assert!(at("load ( ) ..13 . ok ( )")[0].ends_with(&format!("at lines 2, 3, 6, 9 — {ACTION}")));
}

#[test]
fn known_debt_counts_the_occurrences_of_a_gapped_pattern() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file("src/a.rs", CALLS);
    let rule = forbidden("r-swallow", SWALLOW, false);
    let debt = |count| {
        vec![AllowEntry {
            rule: "r-swallow".to_owned(),
            path: "src/a.rs".to_owned(),
            measure: count,
            discharge: "w-swallow".to_owned(),
        }]
    };
    assert!(f.check(std::slice::from_ref(&rule), &debt(3)).is_ok());
    let more = f.check(std::slice::from_ref(&rule), &debt(2));
    assert_eq!(more.errors.len(), 1, "{:?}", more.errors);
    let stale = f.check(std::slice::from_ref(&rule), &debt(4));
    assert_eq!(stale.errors.len(), 1, "{:?}", stale.errors);
}

/// Тестовый модуль посреди файла: при `production_only` его вхождение не считается.
#[test]
fn production_only_leaves_test_code_out_for_a_gapped_pattern() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file(
        "src/a.rs",
        "pub fn f() { load().ok(); }\n#[cfg(test)]\nmod tests {\n    fn t() { load().map_err(|e| e).ok(); }\n}\npub fn g() { load().map_err(|e| e).ok(); }\n",
    );
    let production = f.check(&[forbidden("r-swallow", SWALLOW, true)], &[]);
    assert!(
        production.errors[0].contains("at lines 1, 6 — "),
        "{:?}",
        production.errors
    );
    let everything = f.check(&[forbidden("r-swallow", SWALLOW, false)], &[]);
    assert!(
        everything.errors[0].contains("at lines 1, 4, 6 — "),
        "{:?}",
        everything.errors
    );
}

/// Разрыв, что ложится через тестовый элемент, при `production_only` не засчитывается.
#[test]
fn a_gap_across_a_test_item_is_not_counted_under_production_only() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file(
        "src/a.rs",
        "fn a() {}\n#[cfg(test)]\nfn t() {}\nfn b() {}\n",
    );
    let across = |production_only| {
        f.check(&[forbidden("r-across", "a ..20 b", production_only)], &[])
            .errors
    };
    assert_eq!(across(true), Vec::<String>::new());
    assert_eq!(across(false).len(), 1);
}

// --- MarkerNear ---

/// Окно считается от первой и от последней строки вхождения: пометка под многострочным вхождением
/// засчитана, а пометка далеко от другого вхождения — нет.
#[test]
fn a_marker_near_a_gapped_occurrence_is_counted_from_its_first_and_last_lines() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file(
        "src/a.rs",
        "pub fn f() {\n    let a = load()\n        .map_err(|e| e)\n        .ok();\n    // OK: audited\n    let x = 1;\n    let y = 2;\n    let b = load().ok();\n}\n",
    );
    let verdict = f.check(&[marker("r-marked", SWALLOW, 1)], &[]);
    assert_eq!(
        verdict.errors,
        [format!(
            "src/a.rs: r-marked: pattern `load() ..12 .ok()` without marker `OK:` within 1 line at line 8 — {ACTION}"
        )]
    );
    // Окно 0: только строки самого вхождения; пометка строкой ниже уже не рядом.
    let tight = f.check(&[marker("r-marked", SWALLOW, 0)], &[]);
    assert!(
        tight.errors[0].ends_with(&format!("at lines 2, 8 — {ACTION}")),
        "{:?}",
        tight.errors
    );
}

// --- PatternInventory ---

#[test]
fn an_inventory_pins_the_number_of_gapped_occurrences_per_file() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file("src/a.rs", CALLS);
    let rule = inventory("r-pinned", SWALLOW, "exact");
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

/// Разрыв в проекции — как есть: точки и число не экранируются; правило читается обратно в то же и
/// судит те же места.
#[test]
fn the_projection_of_a_gapped_pattern_reads_back_to_the_same_rule() {
    let rule = forbidden("r-swallow", SWALLOW, true);
    assert_eq!(rule.validate(), Ok(()));
    let text = render_rules(std::slice::from_ref(&rule));
    assert!(
        text.ends_with(
            "r-swallow\tforbidden-pattern\tpattern=load ( ) ..12 . ok ( ),scope=src/**,production_only=true\n"
        ),
        "{text}"
    );
    assert_eq!(parse_rules(&text), Ok(vec![rule.clone()]));
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file("src/a.rs", CALLS);
    let back = parse_rules(&text).expect("the projection reads");
    assert_eq!(
        f.check(&[rule], &[]).errors,
        f.check(&back, &[]).errors,
        "the same places"
    );
}

/// Разрыв рядом со знаком `|`, строкой и запятой: все четыре экранирования проекции сохраняются.
#[test]
fn a_gap_next_to_a_pipe_a_string_and_a_comma_survives_the_projection() {
    for pattern in [
        r#"x \| ..3 "a,b;c"* , ..2 y"#,
        r#"( ..4 ) | , ..1 ;"#,
        "a ..1 b\t..2 c",
    ] {
        let rule = forbidden("r-mixed", pattern, true);
        assert_eq!(rule.validate(), Ok(()), "{pattern}");
        let text = render_rules(std::slice::from_ref(&rule));
        assert_eq!(text.lines().count(), 2, "one line per rule: {text:?}");
        assert_eq!(parse_rules(&text), Ok(vec![rule]), "{pattern}");
    }
}

// --- отказы ---

#[test]
fn a_rule_with_a_bad_gap_is_refused_by_validate_with_the_reason() {
    for (pattern, reason) in [
        ("a ..0 b", "out of range"),
        ("a ..65 b", "out of range"),
        ("a ..08 b", "leading zero"),
        ("a ..8u8 b", "plain decimal"),
        ("a ...8 b", "exactly two dots"),
        ("a .. 8 b", "written `..N`"),
        ("..3 a", "start of an alternative"),
        ("a ..3", "end of an alternative"),
        ("a ..2 ..3 b", "two gaps in a row"),
        ("a ..1 b ..1 c ..1 d ..1 e ..1 f", "at most 4"),
    ] {
        let err = forbidden("r-bad", pattern, false)
            .validate()
            .expect_err(pattern);
        assert!(err.contains(reason), "{pattern}: {err}");
        assert!(err.contains("pattern"), "{pattern}: {err}");
    }
    // Контроль: допустимое рядом с недопустимым.
    assert_eq!(forbidden("r-ok", "a ..64 b", false).validate(), Ok(()));
}

/// Атрибут `RequiredAttr` разрыва не берёт: число в нём отказ, как и было.
#[test]
fn a_required_attribute_with_a_gap_is_refused_as_before() {
    for attr in ["#![cfg(a ..3 b)]", "#![deny(..3)]"] {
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
fn any_change_of_a_gap_loosens_the_rule_and_names_the_pair() {
    let rule = forbidden("r-swallow", SWALLOW, true);
    assert!(rule.loosened_by(&rule.clone()).is_empty());
    // Тот же разрыв, записанный иначе: ничего не стоит.
    assert!(rule
        .loosened_by(&forbidden("r-swallow", "load()..12 .ok()", true))
        .is_empty());
    for (new, pair) in [
        (
            "load ( ) ..13 . ok ( )",
            "`load() ..12 .ok()` -> `load() ..13 .ok()`",
        ),
        (
            "load ( ) ..11 . ok ( )",
            "`load() ..12 .ok()` -> `load() ..11 .ok()`",
        ),
        ("load ( ) . ok ( )", "`load() ..12 .ok()` -> `load().ok()`"),
    ] {
        let knobs = rule.loosened_by(&forbidden("r-swallow", new, true));
        assert_eq!(knobs.len(), 1, "{new}: {knobs:?}");
        assert_eq!(knobs[0].knob, "pattern changed", "{new}");
        assert!(
            knobs[0].detail.starts_with(pair),
            "{new}: {}",
            knobs[0].detail
        );
    }
    // Вставка разрыва в шаблон без него — тоже ручка.
    let plain = forbidden("r-swallow", "load ( ) . ok ( )", true);
    assert_eq!(plain.loosened_by(&rule).len(), 1);
}
