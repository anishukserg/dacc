//! Мера `MarkerNear` по файлам: область, тестовый код и известный долг числом вхождений без
//! пометки с двусторонним храповиком; правила, из-за которых мера появилась (работа
//! w-rule-marker-near). Что считается пометкой и окном — в `marker_near.rs`.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 7 мест на 2026-12-15")]

#[path = "support/fixture.rs"]
mod fixture;
#[path = "support/marker_rules.rs"]
mod marker_rules;
use fixture::Fixture;
use marker_rules::{allow, marker_rule, safety_rule, unmarked};

// --- тестовый код и область ---

const TEST_FILES: [(&str, &str); 4] = [
    (
        "src/inline.rs",
        "fn prod() {}\n#[cfg(test)]\nmod tests {\n    fn t() { unsafe { f() }; }\n}\n",
    ),
    ("src/helper_tests.rs", "fn t() { unsafe { f() }; }\n"),
    (
        "src/whole.rs",
        "#![cfg(test)]\nfn t() { unsafe { f() }; }\n",
    ),
    ("tests/it.rs", "fn t() { unsafe { f() }; }\n"),
];

#[test]
fn test_code_needs_no_marker_when_production_only() {
    let f = Fixture::new();
    for (path, text) in TEST_FILES {
        f.file(path, text);
    }
    f.file("src/lib.rs", "pub mod inline;\n");
    let scope = ["src/**", "tests/**"];
    let strict = [marker_rule(
        "r-safety", "unsafe {", "SAFETY:", 2, &scope, true,
    )];
    let v = f.check(&strict, &[]);
    assert!(v.is_ok(), "{:?}", v.errors);
    // Без production_only те же вхождения требуют пометку.
    let lax = [marker_rule(
        "r-safety", "unsafe {", "SAFETY:", 2, &scope, false,
    )];
    let v = f.check(&lax, &[]);
    assert_eq!(v.errors.len(), 4, "{:?}", v.errors);
    // Контроль: production-код рядом с тестовым по-прежнему требует пометку.
    f.file(
        "src/inline.rs",
        "fn prod() { unsafe { f() }; }\n#[cfg(test)]\nmod tests {\n    fn t() { unsafe { f() }; }\n}\n",
    );
    let v = f.check(&strict, &[]);
    assert_eq!(v.errors, [unmarked("src/inline.rs", "line 1")]);
}

#[test]
fn only_files_of_the_scope_are_judged() {
    let f = Fixture::new();
    f.file("src/ffi/a.rs", "fn a() { unsafe { f() }; }\n")
        .file("src/safe/b.rs", "fn b() { unsafe { f() }; }\n")
        .file("src/gen/c.rs", "fn c() { unsafe { f() }; }\n");
    let rules = [marker_rule(
        "r-safety",
        "unsafe {",
        "SAFETY:",
        2,
        &["src/**", "!src/gen/**", "!src/safe/**"],
        true,
    )];
    let v = f.check(&rules, &[]);
    assert_eq!(v.errors, [unmarked("src/ffi/a.rs", "line 1")]);
    assert_eq!(v.scope_files.get("r-safety"), Some(&1));
}

// --- известный долг: число вхождений без пометки ---

#[test]
fn known_debt_allows_exactly_n_unmarked_occurrences() {
    let f = Fixture::new();
    // Три вхождения, у одного пометка: долг файла — два.
    f.file(
        "src/a.rs",
        "fn a() {\n    unsafe { f() };\n\n\n\n\n    // SAFETY: x\n    unsafe { g() };\n\n\n\n\n    unsafe { h() };\n}\n",
    );
    let rules = safety_rule();
    let v = f.check(&rules, &[allow("src/a.rs", 2)]);
    assert!(v.is_ok(), "{:?}", v.errors);

    let v = f.check(&rules, &[allow("src/a.rs", 1)]);
    assert_eq!(
        v.errors,
        ["src/a.rs: r-safety: pattern `unsafe{` without marker `SAFETY:` within 2 lines at lines 2, 13 — measure 2 is above the recorded 1; fix the violation"]
    );
    let v = f.check(&rules, &[allow("src/a.rs", 3)]);
    assert_eq!(
        v.errors,
        ["src/a.rs: r-safety: measure 2 is below the recorded 3 — lower the allow entry to 2"]
    );
    let v = f.check(&rules, &[]);
    assert_eq!(v.errors, [unmarked("src/a.rs", "lines 2, 13")]);
}

/// Файл без нарушений с записью долга — устаревшая запись; запись на файл вне области — отказ.
#[test]
fn a_stale_or_misplaced_allow_entry_is_refused() {
    let f = Fixture::new();
    f.file(
        "src/a.rs",
        "fn a() {\n    // SAFETY: x\n    unsafe { f() };\n}\n",
    )
    .file("tests/it.rs", "fn t() { unsafe { f() }; }\n");
    let v = f.check(&safety_rule(), &[allow("src/a.rs", 1)]);
    assert_eq!(
        v.errors,
        ["src/a.rs: r-safety: file is within the rule but the allow entry (1) remains — remove the entry"]
    );
    let v = f.check(&safety_rule(), &[allow("tests/it.rs", 1)]);
    assert_eq!(
        v.errors,
        ["tests/it.rs: r-safety: allow entry names a file that is not among the scanned sources — remove the entry"]
    );
}

// --- правила проекта, из-за которых мера появилась ---

/// Четыре скрипта, которые нашёл разбор пилота A, записываются параметрами меры.
#[test]
fn the_pilot_a_scripts_are_expressible() {
    let cases = [
        (
            "#[allow(clippy",
            "JUSTIFIED:",
            "// JUSTIFIED: the lint is wrong here\n#[allow(clippy::too_many_arguments)]\nfn a() {}\n",
            "#[allow(clippy::too_many_arguments)]\nfn a() {}\n",
        ),
        (
            "panic!(",
            "INVARIANT:",
            "fn a() {\n    // INVARIANT: unreachable by construction\n    panic!(\"x\");\n}\n",
            "fn a() {\n    panic!(\"x\");\n}\n",
        ),
        (
            "unreachable!()",
            "INVARIANT:",
            "fn a() {\n    unreachable!() // INVARIANT: closed enum\n}\n",
            "fn a() {\n    unreachable!()\n}\n",
        ),
        (
            "let _ = log.append(",
            "LOG-APPEND-IGNORE-JUSTIFIED",
            "fn a() {\n    // LOG-APPEND-IGNORE-JUSTIFIED: shutdown path\n    let _ = log.append(r);\n}\n",
            "fn a() {\n    let _ = log.append(r);\n}\n",
        ),
    ];
    for (pattern, marker, marked, unmarked_text) in cases {
        let rules = [marker_rule("r-x", pattern, marker, 2, &["src/**"], true)];
        let f = Fixture::new();
        f.file("src/a.rs", marked);
        let v = f.check(&rules, &[]);
        assert!(v.is_ok(), "{pattern}: {:?}", v.errors);
        f.file("src/a.rs", unmarked_text);
        let v = f.check(&rules, &[]);
        assert_eq!(v.errors.len(), 1, "{pattern}: {:?}", v.errors);
        assert!(
            v.errors[0].contains(&format!("without marker `{marker}` within 2 lines")),
            "{pattern}: {:?}",
            v.errors
        );
    }
}
