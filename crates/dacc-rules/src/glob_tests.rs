//! Тесты области: шаблоны путей от корня члена, исключения и сравнение областей для ручки
//! ослабления (сужение — ослабление).

use crate::glob::{scope_change, Glob, Scope, ScopeChange};

fn glob(text: &str) -> Glob {
    Glob::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn scope(globs: &[&str]) -> Scope {
    let owned: Vec<String> = globs.iter().map(|g| (*g).to_owned()).collect();
    Scope::parse(&owned).unwrap_or_else(|e| panic!("{globs:?}: {e}"))
}

fn texts(globs: &[&str]) -> Vec<String> {
    globs.iter().map(|g| (*g).to_owned()).collect()
}

// --- один шаблон ---

#[test]
fn a_literal_glob_matches_only_that_path() {
    let g = glob("src/lib.rs");
    assert!(g.matches("src/lib.rs"));
    assert!(!g.matches("src/lib.rs/x"));
    assert!(!g.matches("src"));
    assert!(!g.matches("lib.rs"));
    assert!(!g.matches("src/Lib.rs"), "регистр значим");
}

#[test]
fn star_stays_within_one_segment() {
    let g = glob("src/*.rs");
    assert!(g.matches("src/a.rs"));
    assert!(g.matches("src/.rs"));
    assert!(!g.matches("src/x/a.rs"));
    assert!(!g.matches("src/a.rsx"));
    let mid = glob("src/a*z.rs");
    assert!(mid.matches("src/az.rs"));
    assert!(mid.matches("src/a-middle-z.rs"));
    assert!(!mid.matches("src/a-middle-y.rs"));
    let two = glob("*a*b*");
    assert!(two.matches("xaxbx"));
    assert!(two.matches("ab"));
    assert!(!two.matches("ba"));
}

#[test]
fn question_mark_is_exactly_one_character() {
    let g = glob("src/?.rs");
    assert!(g.matches("src/a.rs"));
    assert!(g.matches("src/é.rs"), "символ, а не байт");
    assert!(!g.matches("src/ab.rs"));
    assert!(!g.matches("src/.rs"));
}

#[test]
fn double_star_is_zero_or_more_whole_segments() {
    let tail = glob("src/**");
    assert!(tail.matches("src/a.rs"));
    assert!(tail.matches("src/x/y/z.rs"));
    assert!(!tail.matches("tests/a.rs"));
    assert!(!tail.matches("srcx/a.rs"));
    let head = glob("**/a.rs");
    assert!(head.matches("a.rs"));
    assert!(head.matches("x/y/a.rs"));
    assert!(!head.matches("x/y/b.rs"));
    let mid = glob("src/**/mod.rs");
    assert!(mid.matches("src/mod.rs"));
    assert!(mid.matches("src/a/b/mod.rs"));
    assert!(!mid.matches("lib/a/mod.rs"));
    let many = glob("a/**/b/**/c.rs");
    assert!(many.matches("a/b/c.rs"));
    assert!(many.matches("a/x/b/y/z/c.rs"));
    assert!(many.matches("a/b/b/b/c.rs"));
    assert!(!many.matches("a/x/c.rs"));
    assert!(glob("**").matches("any/path/at/all.rs"));
}

#[test]
fn many_double_stars_do_not_blow_up() {
    // Динамическое программирование по сегментам: время растёт линейно, а не степенью.
    let g = glob(&format!("{}x.rs", "**/".repeat(40)));
    let path = format!("{}y.rs", "d/".repeat(60));
    assert!(!g.matches(&path));
    assert!(g.matches(&format!("{}x.rs", "d/".repeat(60))));
}

#[test]
fn malformed_globs_are_refused_with_a_reason() {
    for (text, reason) in [
        ("", "empty"),
        ("/src/a.rs", "empty segment"),
        ("src/", "empty segment"),
        ("src//a.rs", "empty segment"),
        ("./src/a.rs", "`.`"),
        ("src/../a.rs", "`..`"),
        ("src/a b.rs", "whitespace"),
        ("src/a\tb.rs", "whitespace"),
        ("src\\a.rs", "reserved"),
        ("src/[ab].rs", "reserved"),
        ("src/{a,b}.rs", "reserved"),
        ("src/a!.rs", "reserved"),
        ("src/a**.rs", "whole segment"),
        ("src/***", "whole segment"),
        ("src/**a/x", "whole segment"),
        ("!src/a.rs", "reserved"),
    ] {
        let err = Glob::parse(text).expect_err(text);
        assert!(err.contains(reason), "{text:?}: {err}");
    }
}

// --- область: шаблоны и исключения ---

#[test]
fn a_scope_is_includes_minus_excludes() {
    let s = scope(&["src/**", "tests/**", "!src/gen/**", "!**/snapshots/**"]);
    assert!(s.contains("src/a.rs"));
    assert!(s.contains("tests/t.rs"));
    assert!(!s.contains("src/gen/a.rs"));
    assert!(!s.contains("tests/snapshots/a.rs"));
    assert!(!s.contains("benches/a.rs"));
}

#[test]
fn a_scope_needs_an_include_and_valid_globs() {
    for (globs, reason) in [
        (&[][..], "no include"),
        (&["!src/**"][..], "no include"),
        (&["src/**", ""][..], "empty"),
        (&["src/**", "!"][..], "empty"),
        (&["src/**", "!!src/a.rs"][..], "reserved"),
        (&["src/**", "src/a b"][..], "whitespace"),
    ] {
        let owned = texts(globs);
        let err = Scope::parse(&owned).expect_err(&format!("{globs:?}"));
        assert!(err.contains(reason), "{globs:?}: {err}");
    }
}

// --- сравнение областей: что делает область уже (область — там, где правило действует) ---

fn narrower(lines: &[&str]) -> ScopeChange {
    ScopeChange::Narrower(texts(lines))
}

fn incomparable(lines: &[&str]) -> ScopeChange {
    ScopeChange::Incomparable(texts(lines))
}

#[test]
fn a_removed_include_or_an_added_exclude_narrows_the_scope() {
    let old = texts(&["src/query/**", "src/engine/**", "!src/query/gen/**"]);
    assert_eq!(
        scope_change(&old, &texts(&["src/query/**", "!src/query/gen/**"])),
        narrower(&["removed `src/engine/**`"])
    );
    assert_eq!(
        scope_change(
            &old,
            &texts(&[
                "src/query/**",
                "src/engine/**",
                "!src/query/gen/**",
                "!src/engine/x/**"
            ])
        ),
        narrower(&["added the exclusion `src/engine/x/**`"])
    );
    // Каждое сужение — своя строка: снятые включающие шаблоны, потом добавленные исключения.
    assert_eq!(
        scope_change(
            &old,
            &texts(&["src/query/**", "!src/query/gen/**", "!src/x/**"])
        ),
        narrower(&["removed `src/engine/**`", "added the exclusion `src/x/**`"])
    );
}

#[test]
fn an_added_include_or_a_removed_exclude_never_narrows() {
    let old = texts(&["src/query/**", "!src/query/gen/**", "!src/query/old/**"]);
    for wider in [
        &[
            "src/query/**",
            "src/engine/**",
            "!src/query/gen/**",
            "!src/query/old/**",
        ][..],
        &["src/query/**", "!src/query/gen/**"],
        &["src/query/**"],
        &["src/query/**", "src/engine/**"],
    ] {
        assert_eq!(
            scope_change(&old, &texts(wider)),
            ScopeChange::NotNarrower,
            "{wider:?}"
        );
    }
    // Порядок и повторы не важны.
    assert_eq!(
        scope_change(
            &old,
            &texts(&[
                "!src/query/old/**",
                "src/query/**",
                "src/query/**",
                "!src/query/gen/**"
            ])
        ),
        ScopeChange::NotNarrower
    );
    assert_eq!(scope_change(&old, &old), ScopeChange::NotNarrower);
}

#[test]
fn a_rewritten_glob_or_a_mixed_change_is_incomparable() {
    let old = texts(&["src/query/**", "!src/query/gen/**"]);
    // Переписанный шаблон — снятый и добавленный: язык шаблонов не сравнивается, даже когда новый
    // шире прежнего (`src/**` покрывает `src/query/**`).
    assert_eq!(
        scope_change(&old, &texts(&["src/query/*", "!src/query/gen/**"])),
        incomparable(&["removed `src/query/**`", "added `src/query/*`"])
    );
    assert_eq!(
        scope_change(&old, &texts(&["src/**", "!src/query/gen/**"])),
        incomparable(&["removed `src/query/**`", "added `src/**`"])
    );
    // Исключение, переписанное другим: одно добавлено, другое снято.
    assert_eq!(
        scope_change(&old, &texts(&["src/query/**", "!src/query/old/**"])),
        incomparable(&[
            "added the exclusion `src/query/old/**`",
            "removed the exclusion `src/query/gen/**`"
        ])
    );
    // Расширение и сужение в одном изменении: добавлен шаблон и добавлено исключение.
    assert_eq!(
        scope_change(
            &old,
            &texts(&[
                "src/query/**",
                "src/engine/**",
                "!src/query/gen/**",
                "!src/x/**"
            ])
        ),
        incomparable(&["added the exclusion `src/x/**`", "added `src/engine/**`"])
    );
}
