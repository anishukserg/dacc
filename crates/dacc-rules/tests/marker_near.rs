//! Мера `MarkerNear` на крейтах-фикстурах: у каждого вхождения шаблона лексем есть комментарий
//! с пометкой в пределах окна строк; пометка в строке или в атрибуте не в счёт (работа
//! w-rule-marker-near). Область, тестовый код, известный долг — в `marker_near_files.rs`.
#![expect(
    clippy::unnecessary_safety_comment,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]

#[path = "support/fixture.rs"]
mod fixture;
#[path = "support/marker_rules.rs"]
mod marker_rules;
use fixture::Fixture;
use marker_rules::{errors_of, marker_rule, safety_rule, unmarked};

// --- атака: вхождение без пометки ---

#[test]
fn an_unmarked_occurrence_names_file_line_rule_pattern_and_marker() {
    let f = Fixture::new();
    f.file(
        "src/a.rs",
        "//! Docs.\npub fn read(p: *const u8) -> u8 {\n    unsafe { *p }\n}\n",
    );
    let v = f.check(&safety_rule(), &[]);
    assert_eq!(v.errors, [unmarked("src/a.rs", "line 3")]);
    assert!(!v.is_ok());
}

#[test]
fn every_unmarked_occurrence_is_named_in_line_order_and_a_long_list_is_folded() {
    let f = Fixture::new();
    let blocks = |n: usize| "    unsafe { f() };\n\n\n\n\n".repeat(n);
    f.file("src/few.rs", &format!("fn a() {{\n{}}}\n", blocks(3)))
        .file("src/many.rs", &format!("fn a() {{\n{}}}\n", blocks(12)));
    let v = f.check(&safety_rule(), &[]);
    assert_eq!(
        v.errors,
        [
            unmarked("src/few.rs", "lines 2, 7, 12"),
            unmarked(
                "src/many.rs",
                "lines 2, 7, 12, 17, 22, 27, 32, 37, 42, 47, and 2 more"
            ),
        ]
    );
}

// --- контроль: пометка в комментарии в пределах окна ---

#[test]
fn a_marker_in_a_comment_within_the_window_passes() {
    for (name, body) in [
        (
            "above",
            "fn a() {\n    // SAFETY: the pointer is valid.\n    unsafe { f() };\n}\n",
        ),
        (
            "two above",
            "fn a() {\n    // SAFETY: valid.\n\n    unsafe { f() };\n}\n",
        ),
        (
            "below",
            "fn a() {\n    unsafe { f() };\n    // SAFETY: valid.\n}\n",
        ),
        (
            "two below",
            "fn a() {\n    unsafe { f() };\n\n    // SAFETY: valid.\n}\n",
        ),
        (
            "trailing",
            "fn a() {\n    unsafe { f() }; // SAFETY: valid\n}\n",
        ),
        (
            "same line before",
            "fn a() {\n    /* SAFETY: valid */ unsafe { f() };\n}\n",
        ),
    ] {
        let errors = errors_of(body);
        assert!(errors.is_empty(), "{name}: {errors:?}");
    }
}

/// Окно двустороннее и включает свою границу: пометка на расстоянии `window` проходит, на
/// расстоянии `window + 1` нет — и сверху, и снизу.
#[test]
fn the_window_is_two_sided_and_inclusive() {
    let f = Fixture::new();
    // Вхождение на строке 4; пометка выше на 2 (строка 2) и ниже на 2 (строка 6) — в окне.
    f.file(
        "src/up_edge.rs",
        "fn a() {\n    // SAFETY: x\n\n    unsafe { f() };\n}\n",
    )
    .file(
        "src/down_edge.rs",
        "fn a() {\n\n\n    unsafe { f() };\n\n    // SAFETY: x\n}\n",
    )
    // Пометка выше на 3 и ниже на 3 — за окном.
    .file(
        "src/up_out.rs",
        "fn a() {\n    // SAFETY: x\n\n\n    unsafe { f() };\n}\n",
    )
    .file(
        "src/down_out.rs",
        "fn a() {\n    unsafe { f() };\n\n\n    // SAFETY: x\n}\n",
    );
    let v = f.check(&safety_rule(), &[]);
    assert_eq!(
        v.errors,
        [
            unmarked("src/down_out.rs", "line 2"),
            unmarked("src/up_out.rs", "line 5"),
        ]
    );
}

#[test]
fn window_zero_looks_at_the_line_of_the_occurrence_only() {
    let f = Fixture::new();
    f.file(
        "src/same.rs",
        "fn a() {\n    unsafe { f() }; // SAFETY: x\n}\n",
    )
    .file(
        "src/above.rs",
        "fn a() {\n    // SAFETY: x\n    unsafe { f() };\n}\n",
    );
    let rules = [marker_rule(
        "r-safety",
        "unsafe {",
        "SAFETY:",
        0,
        &["src/**"],
        true,
    )];
    let v = f.check(&rules, &[]);
    assert_eq!(
        v.errors,
        ["src/above.rs: r-safety: pattern `unsafe{` without marker `SAFETY:` within 0 lines at line 3 — fix the violation or record known debt"]
    );
}

#[test]
fn a_window_larger_than_the_file_does_not_overflow() {
    let f = Fixture::new();
    f.file("src/a.rs", "unsafe { f() }\n\n\n\n\n// SAFETY: x\n");
    let rules = [marker_rule(
        "r-safety",
        "unsafe {",
        "SAFETY:",
        usize::MAX,
        &["src/**"],
        true,
    )];
    assert!(f.check(&rules, &[]).is_ok());
}

// --- контроль и атака: что считается комментарием ---

#[test]
fn a_marker_outside_the_window_fails() {
    let errors = errors_of(
        "// SAFETY: this comment is far away.\nfn a() {\n    let x = 1;\n    let y = 2;\n    unsafe { f() };\n}\n",
    );
    assert_eq!(errors, [unmarked("src/a.rs", "line 5")]);
}

/// Пометка в строковом литерале любой формы и в атрибуте `#[doc = "…"]` — не комментарий.
#[test]
fn a_marker_inside_a_string_fails() {
    for (name, body) in [
        (
            "string above",
            "fn a() {\n    let _s = \"SAFETY: valid\";\n    unsafe { f() };\n}\n",
        ),
        (
            "string on the line",
            "fn a() {\n    unsafe { f(\"SAFETY: valid\") };\n}\n",
        ),
        (
            "raw string",
            "fn a() {\n    let _s = r#\"// SAFETY: valid\"#;\n    unsafe { f() };\n}\n",
        ),
        (
            "byte string",
            "fn a() {\n    let _s = b\"SAFETY: valid\";\n    unsafe { f() };\n}\n",
        ),
        (
            "string that looks like a comment",
            "fn a() {\n    let _s = \"// SAFETY: valid\";\n    unsafe { f() };\n}\n",
        ),
        (
            "doc attribute",
            "#[doc = \"SAFETY: valid\"]\nfn a() {\n    unsafe { f() };\n}\n",
        ),
        (
            "multi-line string",
            "fn a() {\n    let _s = \"first\nSAFETY: valid\";\n    unsafe { f() };\n}\n",
        ),
    ] {
        let errors = errors_of(body);
        assert_eq!(errors.len(), 1, "{name}: {errors:?}");
        assert!(errors[0].contains("without marker `SAFETY:`"), "{name}");
    }
    // Контроль того же файла: комментарий рядом со строкой пометку даёт.
    let ok = errors_of("fn a() {\n    let _s = \"x\"; // SAFETY: valid\n    unsafe { f() };\n}\n");
    assert!(ok.is_empty(), "{ok:?}");
}

/// Комментарий — любой из шести видов, которые различает лексер; документирующий тоже.
#[test]
fn every_comment_form_carries_the_marker() {
    for (form, comment) in [
        ("line", "// SAFETY: x"),
        ("outer doc", "/// SAFETY: x"),
        ("inner doc", "//! SAFETY: x"),
        ("block", "/* SAFETY: x */"),
        ("outer doc block", "/** SAFETY: x */"),
        ("inner doc block", "/*! SAFETY: x */"),
        ("nested block", "/* outer /* SAFETY: x */ outer */"),
        ("no space", "//SAFETY: x"),
        ("in the middle", "// see the notes. SAFETY: x. done"),
    ] {
        let errors = errors_of(&format!(
            "fn a() {{\n    {comment}\n    unsafe {{ f() }};\n}}\n"
        ));
        assert!(errors.is_empty(), "{form}: {errors:?}");
    }
}

/// Близость считается по строке пометки, а не по строке начала блочного комментария.
#[test]
fn a_block_comment_counts_by_the_line_of_the_marker() {
    // Комментарий начинается на строке 2, пометка на строке 5, вхождение на строке 6.
    let near = errors_of(
        "fn a() {\n    /* the reason:\n       it is valid,\n       and aligned;\n       SAFETY: x */\n    unsafe { f() };\n}\n",
    );
    assert!(near.is_empty(), "{near:?}");
    // Комментарий начинается на строке 2, пометка на строке 3 — вхождение на строке 7 далеко.
    let far = errors_of(
        "fn a() {\n    /* SAFETY: x\n       more words,\n       more words,\n       more words */\n\n    unsafe { f() };\n}\n",
    );
    assert_eq!(far, [unmarked("src/a.rs", "line 7")]);
}

#[test]
fn the_marker_is_matched_exactly() {
    for text in [
        "// safety: x",
        "// SAFETY x",
        "// Safety: x",
        "// S A F E T Y:",
    ] {
        let errors = errors_of(&format!(
            "fn a() {{\n    {text}\n    unsafe {{ f() }};\n}}\n"
        ));
        assert_eq!(errors.len(), 1, "{text}: {errors:?}");
    }
}

// --- вхождения ---

#[test]
fn every_occurrence_needs_a_marker_within_its_own_window() {
    let f = Fixture::new();
    // Строки 2 и 4 покрыты пометкой на строке 3; вхождение на строке 12 — нет.
    f.file(
        "src/a.rs",
        "fn a() {\n    unsafe { f() };\n    // SAFETY: both\n    unsafe { g() };\n\n\n\n\n\n\n\n    unsafe { h() };\n}\n",
    );
    let v = f.check(&safety_rule(), &[]);
    assert_eq!(v.errors, [unmarked("src/a.rs", "line 12")]);
}

#[test]
fn a_pattern_in_a_comment_or_a_string_is_not_an_occurrence() {
    let errors = errors_of(
        "// unsafe { f() }\n/* unsafe { f() } */\n/// unsafe { f() }\nconst A: &str = \"unsafe { f() }\";\nconst B: &str = r#\"unsafe { f() }\"#;\nunsafe fn c() {}\n",
    );
    assert!(errors.is_empty(), "{errors:?}");
}

/// Вхождение, разбросанное по строкам, занимает их все: пометка в пределах окна от любой.
#[test]
fn an_occurrence_spread_over_lines_is_judged_by_its_whole_span() {
    // `unsafe` на строке 2 и `{` на строке 6; пометка на строке 8 — в окне от последней строки.
    let spread = errors_of("fn a() {\n    unsafe\n\n\n\n    { f() };\n\n    // SAFETY: x\n}\n");
    assert!(spread.is_empty(), "{spread:?}");
    // Комментарий внутри вхождения тоже считается.
    let inside = errors_of("fn a() {\n    unsafe /* SAFETY: x */ { f() };\n}\n");
    assert!(inside.is_empty(), "{inside:?}");
    // Строка названа по первому токену.
    let far = errors_of("fn a() {\n    unsafe\n\n\n\n    { f() };\n}\n");
    assert_eq!(far, [unmarked("src/a.rs", "line 2")]);
}
