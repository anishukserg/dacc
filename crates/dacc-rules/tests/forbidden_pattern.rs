//! Мера `ForbiddenPattern` на крейтах-фикстурах: шаблон лексем, а не текста; область; тестовый
//! код; известный долг числом вхождений и двусторонний храповик (работа w-rule-forbidden-pattern).
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use dacc_rules::{AllowEntry, MeasureBuf, Rule};

#[path = "support/fixture.rs"]
mod fixture;
use fixture::Fixture;

fn forbidden(id: &str, pattern: &str, scope: &[&str], production_only: bool) -> Rule {
    Rule::new(
        id,
        MeasureBuf::ForbiddenPattern {
            pattern: pattern.to_owned(),
            scope: scope.iter().map(|g| (*g).to_owned()).collect(),
            production_only,
        },
    )
}

/// `std::env::var` запрещён везде в `src/`, кроме тестового кода.
fn env_rule() -> Vec<Rule> {
    vec![forbidden("r-env", "std::env::var", &["src/**"], true)]
}

fn allow(rule: &str, path: &str, count: usize) -> AllowEntry {
    AllowEntry {
        rule: rule.to_owned(),
        path: path.to_owned(),
        measure: count,
        discharge: "w-settings".to_owned(),
    }
}

const ACTION: &str = "fix the violation or record known debt";

// --- атака: запрещённый токен в production-коде ---

#[test]
fn a_forbidden_token_in_production_code_names_file_line_rule_and_pattern() {
    let f = Fixture::new();
    f.file(
        "src/a.rs",
        "//! Docs.\npub fn read() -> Option<String> {\n    std::env::var(\"X\").ok()\n}\n",
    );
    let v = f.check(&env_rule(), &[]);
    assert_eq!(
        v.errors,
        [format!(
            "src/a.rs: r-env: pattern `std::env::var` forbidden at line 3 — {ACTION}"
        )]
    );
    assert!(!v.is_ok());
}

#[test]
fn every_occurrence_is_named_in_line_order_and_a_long_list_is_folded() {
    let f = Fixture::new();
    let calls = |n: usize| "let _ = std::env::var(\"X\");\n".repeat(n);
    f.file("src/few.rs", &format!("fn a() {{\n{}}}\n", calls(3)))
        .file("src/many.rs", &format!("fn a() {{\n{}}}\n", calls(12)));
    let v = f.check(&env_rule(), &[]);
    assert_eq!(
        v.errors,
        [
            format!("src/few.rs: r-env: pattern `std::env::var` forbidden at lines 2, 3, 4 — {ACTION}"),
            format!(
                "src/many.rs: r-env: pattern `std::env::var` forbidden at lines 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, and 2 more — {ACTION}"
            ),
        ]
    );
}

// --- контроль: тот же токен вне кода ---

#[test]
fn the_same_token_in_a_comment_or_a_string_passes() {
    let f = Fixture::new();
    f.file(
        "src/a.rs",
        r##"//! Reads std::env::var only in the settings route.
// std::env::var("X") — a line comment
/* std::env::var("X") — a block comment /* nested std::env::var */ */
/// std::env::var in a doc comment
pub const A: &str = "std::env::var";
pub const B: &str = r#"std::env::var("X")"#;
pub const C: &[u8] = b"std::env::var";
pub const D: &str = "line one
std::env::var on line two";
#[doc = "std::env::var"]
pub fn f() {}
"##,
    );
    let v = f.check(&env_rule(), &[]);
    assert!(v.is_ok(), "{:?}", v.errors);
    // Контроль того же файла: рядом с литералами токен в коде находится.
    f.file(
        "src/b.rs",
        "pub const A: &str = \"std::env::var\";\npub fn g() { let _ = std::env::var(\"X\"); }\n",
    );
    assert_eq!(f.check(&env_rule(), &[]).errors.len(), 1);
}

#[test]
fn identifiers_are_matched_whole_and_paths_in_full() {
    let f = Fixture::new();
    f.file(
        "src/a.rs",
        "use std::rc::{Rc, Weak};\nstruct Rcx;\nstruct Arc;\nfn rc() {}\nfn g(x: Rc<u8>) {}\n",
    );
    let v = f.check(&[forbidden("r-rc", "Rc", &["src/**"], true)], &[]);
    assert_eq!(
        v.errors,
        [format!(
            "src/a.rs: r-rc: pattern `Rc` forbidden at lines 1, 5 — {ACTION}"
        )]
    );
    f.file(
        "src/b.rs",
        "fn a() { std::env::var_os(\"X\"); std::env::vars(); }\n",
    );
    assert_eq!(f.check(&env_rule(), &[]).errors, Vec::<String>::new());
}

#[test]
fn a_path_spread_over_lines_is_one_occurrence_at_its_first_line() {
    let f = Fixture::new();
    f.file(
        "src/a.rs",
        "fn a() {\n    let _ = std\n        ::env /* c */\n        ::var(\"X\");\n}\n",
    );
    let v = f.check(&env_rule(), &[]);
    assert_eq!(
        v.errors,
        [format!(
            "src/a.rs: r-env: pattern `std::env::var` forbidden at line 2 — {ACTION}"
        )]
    );
}

// --- тестовый код ---

const TEST_FILES: [(&str, &str); 5] = [
    (
        "src/inline.rs",
        "fn prod() {}\n#[cfg(test)]\nmod tests {\n    fn t() { std::env::var(\"X\"); }\n}\n",
    ),
    ("src/helper_tests.rs", "fn t() { std::env::var(\"X\"); }\n"),
    ("src/tests.rs", "fn t() { std::env::var(\"X\"); }\n"),
    (
        "src/whole.rs",
        "#![cfg(test)]\nfn t() { std::env::var(\"X\"); }\n",
    ),
    ("tests/it.rs", "fn t() { std::env::var(\"X\"); }\n"),
];

#[test]
fn the_same_token_in_test_code_passes_when_production_only() {
    let f = Fixture::new();
    for (path, text) in TEST_FILES {
        f.file(path, text);
    }
    f.file("src/lib.rs", "pub mod inline;\n");
    let rules = [forbidden(
        "r-env",
        "std::env::var",
        &["src/**", "tests/**"],
        true,
    )];
    let v = f.check(&rules, &[]);
    assert!(v.is_ok(), "{:?}", v.errors);
    // Контроль: производственный код рядом с тестовым по-прежнему ловится.
    f.file(
        "src/inline.rs",
        "fn prod() { std::env::var(\"P\"); }\n#[cfg(test)]\nmod tests {\n    fn t() { std::env::var(\"X\"); }\n}\n",
    );
    let v = f.check(&rules, &[]);
    assert_eq!(
        v.errors,
        [format!(
            "src/inline.rs: r-env: pattern `std::env::var` forbidden at line 1 — {ACTION}"
        )]
    );
}

#[test]
fn without_production_only_test_code_is_checked_too() {
    let f = Fixture::new();
    for (path, text) in TEST_FILES {
        f.file(path, text);
    }
    let rules = [forbidden(
        "r-env",
        "std::env::var",
        &["src/**", "tests/**"],
        false,
    )];
    let v = f.check(&rules, &[]);
    let paths: Vec<&str> = v
        .errors
        .iter()
        .map(|e| e.split(':').next().unwrap_or(""))
        .collect();
    assert_eq!(
        paths,
        [
            "src/helper_tests.rs",
            "src/inline.rs",
            "src/tests.rs",
            "src/whole.rs",
            "tests/it.rs"
        ]
    );
    assert!(v.errors[1].contains("at line 4"), "{:?}", v.errors);
}

// --- известный долг: число вхождений, храповик в обе стороны ---

fn three_calls() -> Fixture {
    let f = Fixture::new();
    f.file(
        "src/a.rs",
        "fn a() {\n    std::env::var(\"A\");\n    std::env::var(\"B\");\n    std::env::var(\"C\");\n}\n",
    );
    f
}

#[test]
fn known_debt_allows_exactly_the_recorded_count() {
    let f = three_calls();
    let v = f.check(&env_rule(), &[allow("r-env", "src/a.rs", 3)]);
    assert!(v.is_ok(), "{:?}", v.errors);
}

#[test]
fn one_more_occurrence_than_recorded_is_an_error() {
    let f = three_calls();
    let v = f.check(&env_rule(), &[allow("r-env", "src/a.rs", 2)]);
    assert_eq!(
        v.errors,
        ["src/a.rs: r-env: pattern `std::env::var` forbidden at lines 2, 3, 4 — measure 3 is above the recorded 2; fix the violation"]
    );
}

#[test]
fn fewer_occurrences_than_recorded_is_a_stale_entry_and_also_an_error() {
    let f = three_calls();
    let v = f.check(&env_rule(), &[allow("r-env", "src/a.rs", 4)]);
    assert_eq!(
        v.errors,
        ["src/a.rs: r-env: measure 3 is below the recorded 4 — lower the allow entry to 3"]
    );
}

#[test]
fn a_paid_off_file_keeps_no_entry() {
    let f = Fixture::new();
    f.file("src/a.rs", "fn a() {}\n");
    let v = f.check(&env_rule(), &[allow("r-env", "src/a.rs", 3)]);
    assert_eq!(
        v.errors,
        ["src/a.rs: r-env: file is within the rule but the allow entry (3) remains — remove the entry"]
    );
}

#[test]
fn an_entry_on_a_file_the_rule_does_not_scan_is_stale() {
    let f = Fixture::new();
    f.file("src/query/a.rs", "fn a() { std::env::var(\"A\"); }\n")
        .file("src/other/b.rs", "fn b() { std::env::var(\"B\"); }\n")
        .file("tests/it.rs", "fn t() { std::env::var(\"T\"); }\n");
    let rules = [forbidden(
        "r-env",
        "std::env::var",
        &["src/query/**", "tests/**"],
        true,
    )];
    let entries = [
        allow("r-env", "src/query/a.rs", 1),
        allow("r-env", "src/other/b.rs", 1),
        allow("r-env", "tests/it.rs", 1),
    ];
    let v = f.check(&rules, &entries);
    // `b.rs` вне области, `it.rs` тестовый при production_only: запись на них — запись на файл,
    // которого правило не сканирует; само вхождение там нарушением не считается.
    assert_eq!(
        v.errors,
        [
            "src/other/b.rs: r-env: allow entry names a file that is not among the scanned sources — remove the entry",
            "tests/it.rs: r-env: allow entry names a file that is not among the scanned sources — remove the entry",
        ]
    );
}

// --- область ---

#[test]
fn the_scope_limits_where_the_pattern_is_forbidden() {
    let f = Fixture::new();
    let call = "fn a() { std::env::var(\"A\"); }\n";
    f.file("src/query/exec/a.rs", call)
        .file("src/query/gen/b.rs", call)
        .file("src/settings/c.rs", call)
        .file("src/d.rs", call);
    let rules = [forbidden(
        "r-env",
        "std::env::var",
        &["src/query/**", "!src/query/gen/**"],
        true,
    )];
    let v = f.check(&rules, &[]);
    assert_eq!(
        v.errors,
        [format!(
            "src/query/exec/a.rs: r-env: pattern `std::env::var` forbidden at line 1 — {ACTION}"
        )]
    );
}

#[test]
fn rules_with_different_patterns_keep_separate_counts_in_one_file() {
    let f = Fixture::new();
    f.file(
        "src/a.rs",
        "use std::rc::Rc;\nuse std::cell::RefCell;\nstruct S(Rc<RefCell<u8>>);\n",
    );
    let rules = [
        forbidden("r-rc", "Rc", &["src/**"], true),
        forbidden("r-refcell", "RefCell", &["src/**"], true),
    ];
    let entries = [
        allow("r-rc", "src/a.rs", 2),
        allow("r-refcell", "src/a.rs", 1),
    ];
    let v = f.check(&rules, &entries);
    assert_eq!(
        v.errors,
        ["src/a.rs: r-refcell: pattern `RefCell` forbidden at lines 2, 3 — measure 2 is above the recorded 1; fix the violation"]
    );
}

// --- fail-closed ---

#[test]
fn a_rule_with_an_unusable_measure_is_an_error_not_a_pass() {
    let f = Fixture::new();
    f.file("src/a.rs", "fn a() { std::env::var(\"A\"); }\n");
    for (pattern, scope, reason) in [
        ("", &["src/**"][..], "parameter `pattern`"),
        ("\"open", &["src/**"][..], "parameter `pattern`"),
        ("Rc", &[][..], "parameter `scope`"),
        ("Rc", &["!src/**"][..], "parameter `scope`"),
    ] {
        let rules = [forbidden("r-bad", pattern, scope, true)];
        let v = f.check(&rules, &[allow("r-bad", "src/a.rs", 1)]);
        assert_eq!(v.errors.len(), 1, "{pattern:?} {scope:?}: {:?}", v.errors);
        assert!(
            v.errors[0].starts_with(".: r-bad: invalid measure (") && v.errors[0].contains(reason),
            "{pattern:?} {scope:?}: {}",
            v.errors[0]
        );
    }
}

#[test]
fn an_unparsable_file_is_an_error_and_takes_no_second_ratchet_error() {
    let f = Fixture::new();
    f.file("src/ok.rs", "fn a() {}\n")
        .file("src/open.rs", "fn a() { \"never closed\n");
    let v = f.check(&env_rule(), &[allow("r-env", "src/open.rs", 1)]);
    assert_eq!(v.errors.len(), 1, "{:?}", v.errors);
    assert!(v.errors[0].starts_with("src/open.rs: check: cannot parse file"));
}

#[test]
fn the_verdict_is_sorted_and_repeatable() {
    let f = Fixture::new();
    let call = "fn a() { std::env::var(\"A\"); }\n";
    for name in ["z", "a/deep", "m"] {
        f.file(&format!("src/{name}.rs"), call);
    }
    let first = f.check(&env_rule(), &[]);
    let mut sorted = first.errors.clone();
    sorted.sort();
    assert_eq!(first.errors, sorted);
    assert_eq!(first.errors.len(), 3);
    assert_eq!(first, f.check(&env_rule(), &[]));
}

// --- сколько файлов сканирует правило с областью (для вывода о пустой области в калитке) ---

#[test]
fn the_verdict_counts_the_files_each_scoped_rule_scans() {
    let f = Fixture::new();
    f.file("src/query/a.rs", "fn a() {}\n")
        .file("src/query/b.rs", "fn b() {}\n")
        .file("src/other.rs", "fn c() {}\n")
        .file("tests/it.rs", "fn t() {}\n");
    let rules = [
        forbidden("r-query", "Rc", &["src/query/**"], true),
        // Все файлы, кроме тестовых: при `production_only` тестовые правило не сканирует.
        forbidden("r-all", "Rc", &["**"], true),
        forbidden("r-all-tests", "Rc", &["**"], false),
        forbidden("r-excluded", "Rc", &["src/**", "!src/**"], true),
        forbidden("r-tests", "Rc", &["tests/**"], true),
        forbidden("r-typo", "Rc", &["src/qeury/**"], true),
        // Негодная мера ничего не сканирует и счёта не получает; мера без области — тоже.
        forbidden("r-bad", "", &["src/**"], true),
        Rule::new(
            "r-size",
            MeasureBuf::FileLines {
                limit: 100,
                test_limit: 100,
            },
        ),
    ];
    let v = f.check(&rules, &[]);
    let counts: Vec<(&str, usize)> = v
        .scope_files
        .iter()
        .map(|(id, n)| (id.as_str(), *n))
        .collect();
    assert_eq!(
        counts,
        [
            ("r-all", 3),
            ("r-all-tests", 4),
            ("r-excluded", 0),
            ("r-query", 2),
            ("r-tests", 0),
            ("r-typo", 0),
        ]
    );
}
