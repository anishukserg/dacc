//! Мера `PatternInventory` на крейтах-фикстурах: вхождения шаблона лексем сверяются с закреплённым
//! списком по файлам. `exact` — равенство в обе стороны, `ratchet-down` — вхождений не больше
//! закреплённого, а меньше — не ошибка (работа w-rule-pattern-inventory). Закреплённые числа
//! приходят записями `dacc.allow` правила, как известный долг других мер, но долгом не являются.
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 4 места на 2026-12-15")]

use dacc_rules::{AllowEntry, MeasureBuf, Rule};

#[path = "support/fixture.rs"]
mod fixture;
use fixture::Fixture;

fn inventory(id: &str, pattern: &str, scope: &[&str], production_only: bool, mode: &str) -> Rule {
    Rule::new(
        id,
        MeasureBuf::PatternInventory {
            pattern: pattern.to_owned(),
            scope: scope.iter().map(|g| (*g).to_owned()).collect(),
            production_only,
            mode: mode.to_owned(),
        },
    )
}

/// Каждый `unsafe {` в `src/` обязан быть в списке; тестовый код не считается.
fn unsafe_rule(mode: &str) -> Vec<Rule> {
    vec![inventory("r-unsafe", "unsafe {", &["src/**"], true, mode)]
}

/// Закреплённое число вхождений файла; погашения у закрепления нет.
fn pin(path: &str, count: usize) -> AllowEntry {
    AllowEntry {
        rule: "r-unsafe".to_owned(),
        path: path.to_owned(),
        measure: count,
        discharge: "inventory".to_owned(),
    }
}

/// `n` функций с одним `unsafe {` каждая: вхождения на строках 2, 5, 8, …
fn sites(n: usize) -> String {
    let mut out = String::new();
    for i in 1..=n {
        out.extend([
            "pub fn f",
            &i.to_string(),
            "(p: *const u8) -> u8 {\n    unsafe { *p }\n}\n",
        ]);
    }
    out
}

const EXACT: &str = "exact";
const DOWN: &str = "ratchet-down";
const NEW_SITE: &str = "remove the new occurrence or record it in the inventory";

/// Нарушение выше закреплённого: имя файла, правило, ожидаемое и найденное числа и строки.
fn over(path: &str, mode: &str, expected: usize, found: usize, at: &str) -> String {
    let verb = if mode == EXACT {
        "expects"
    } else {
        "allows at most"
    };
    format!(
        "{path}: r-unsafe: pattern `unsafe{{`: the inventory {verb} {}, found {found} at {at} — {NEW_SITE}",
        count(expected)
    )
}

/// Нарушение ниже закреплённого (только `exact`).
fn under(path: &str, expected: usize, found: usize) -> String {
    let action = if found == 0 {
        "remove the inventory entry".to_owned()
    } else {
        format!("lower the inventory entry to {found}")
    };
    format!(
        "{path}: r-unsafe: pattern `unsafe{{`: the inventory expects {}, found {found} — {action}",
        count(expected)
    )
}

/// Закрепление названо, а файла среди сканируемых нет.
fn unscanned(path: &str, expected: usize) -> String {
    format!(
        "{path}: r-unsafe: pattern `unsafe{{`: the inventory expects {}, found 0 — the file is not among the files the rule scans; remove the inventory entry",
        count(expected)
    )
}

fn count(n: usize) -> String {
    format!("{n} occurrence{}", if n == 1 { "" } else { "s" })
}

// --- контроль: список совпал ---

#[test]
fn an_inventory_that_matches_the_sites_passes_in_both_modes() {
    let f = Fixture::new();
    f.file("src/a.rs", &sites(2))
        .file("src/b.rs", &sites(1))
        .file("src/c.rs", "pub fn quiet() {}\n");
    for mode in [EXACT, DOWN] {
        let v = f.check(
            &unsafe_rule(mode),
            &[pin("src/a.rs", 2), pin("src/b.rs", 1)],
        );
        assert!(v.is_ok(), "{mode}: {:?}", v.errors);
        // Правило с областью сканирует три файла: пустой проверкой оно не стало.
        assert_eq!(v.scope_files.get("r-unsafe"), Some(&3), "{mode}");
    }
}

// --- атака: новое вхождение ---

#[test]
fn a_new_unsafe_site_in_a_pinned_file_fails_exact_naming_expected_and_found() {
    let f = Fixture::new();
    f.file("src/a.rs", &sites(3));
    let v = f.check(&unsafe_rule(EXACT), &[pin("src/a.rs", 2)]);
    assert_eq!(v.errors, [over("src/a.rs", EXACT, 2, 3, "lines 2, 5, 8")]);
    assert!(!v.is_ok());
    // Контроль: то же закрепление и файл с двумя вхождениями.
    f.file("src/a.rs", &sites(2));
    assert!(f.check(&unsafe_rule(EXACT), &[pin("src/a.rs", 2)]).is_ok());
}

#[test]
fn a_new_unsafe_site_in_a_file_without_a_pin_fails_exact_with_zero_expected() {
    let f = Fixture::new();
    f.file("src/a.rs", &sites(1)).file("src/new.rs", &sites(1));
    let v = f.check(&unsafe_rule(EXACT), &[pin("src/a.rs", 1)]);
    assert_eq!(v.errors, [over("src/new.rs", EXACT, 0, 1, "line 2")]);
}

#[test]
fn without_any_pin_every_site_is_named() {
    let f = Fixture::new();
    f.file("src/a.rs", &sites(2));
    for mode in [EXACT, DOWN] {
        let v = f.check(&unsafe_rule(mode), &[]);
        assert_eq!(
            v.errors,
            [over("src/a.rs", mode, 0, 2, "lines 2, 5")],
            "{mode}"
        );
    }
}

// --- разница режимов: убранное вхождение ---

#[test]
fn a_removed_site_fails_exact_and_passes_ratchet_down() {
    let f = Fixture::new();
    f.file("src/a.rs", &sites(1));
    let v = f.check(&unsafe_rule(EXACT), &[pin("src/a.rs", 2)]);
    assert_eq!(v.errors, [under("src/a.rs", 2, 1)]);
    let v = f.check(&unsafe_rule(DOWN), &[pin("src/a.rs", 2)]);
    assert!(v.is_ok(), "{:?}", v.errors);
}

/// Файл остался без вхождений, файл удалён, файл ушёл из области: в `exact` каждый — отдельное
/// расхождение со своим текстом, в `ratchet-down` — ни одной ошибки.
#[test]
fn a_file_that_lost_every_site_or_left_the_scan_fails_exact_and_passes_ratchet_down() {
    let f = Fixture::new();
    f.file("src/quiet.rs", "pub fn quiet() {}\n")
        .file("tests/it.rs", &sites(1));
    let pins = [
        pin("src/gone.rs", 2),
        pin("src/quiet.rs", 3),
        pin("tests/it.rs", 1),
    ];
    let v = f.check(&unsafe_rule(EXACT), &pins);
    assert_eq!(
        v.errors,
        [
            unscanned("src/gone.rs", 2),
            under("src/quiet.rs", 3, 0),
            unscanned("tests/it.rs", 1),
        ]
    );
    let v = f.check(&unsafe_rule(DOWN), &pins);
    assert!(v.is_ok(), "{:?}", v.errors);
}

/// `ratchet-down` не знает устаревшей записи: ни одна из пяти мелких убыли не даёт ошибки, а
/// строгий храповик известного долга назвал бы каждую.
#[test]
fn ratchet_down_never_reports_a_stale_entry() {
    let f = Fixture::new();
    f.file("src/a.rs", &sites(1))
        .file("src/b.rs", "pub fn quiet() {}\n");
    let pins = [
        pin("src/a.rs", 4),
        pin("src/b.rs", 2),
        pin("src/gone.rs", 1),
        pin("tests/it.rs", 1),
    ];
    let v = f.check(&unsafe_rule(DOWN), &pins);
    assert!(v.is_ok(), "{:?}", v.errors);
    assert!(v.render().is_empty());
}

// --- ratchet-down судит рост ---

#[test]
fn ratchet_down_fails_above_the_pin_and_for_an_unpinned_file() {
    let f = Fixture::new();
    f.file("src/a.rs", &sites(3))
        .file("src/b.rs", &sites(1))
        .file("src/c.rs", &sites(1));
    let v = f.check(
        &unsafe_rule(DOWN),
        &[pin("src/a.rs", 2), pin("src/b.rs", 1)],
    );
    assert_eq!(
        v.errors,
        [
            over("src/a.rs", DOWN, 2, 3, "lines 2, 5, 8"),
            over("src/c.rs", DOWN, 0, 1, "line 2"),
        ]
    );
}

/// Вхождение, перенесённое из закреплённого файла в другой, — рост в другом файле: убыль в
/// первом `ratchet-down` прощает, рост во втором — нет; `exact` называет оба.
#[test]
fn a_site_moved_to_another_file_is_growth_there() {
    let f = Fixture::new();
    f.file("src/a.rs", &sites(1)).file("src/b.rs", &sites(1));
    let pins = [pin("src/a.rs", 2)];
    let v = f.check(&unsafe_rule(DOWN), &pins);
    assert_eq!(v.errors, [over("src/b.rs", DOWN, 0, 1, "line 2")]);
    let v = f.check(&unsafe_rule(EXACT), &pins);
    assert_eq!(
        v.errors,
        [
            under("src/a.rs", 2, 1),
            over("src/b.rs", EXACT, 0, 1, "line 2")
        ]
    );
}

// --- что считается вхождением и где ---

/// Шаблон лексем: комментарий, строка и другой шаблон вхождением не считаются.
#[test]
fn only_code_tokens_count_as_sites() {
    let f = Fixture::new();
    f.file(
        "src/a.rs",
        "// unsafe { in a comment }\n/* unsafe { in a block } */\npub const S: &str = \"unsafe { in a string }\";\npub unsafe fn f() {}\npub fn g() {\n    let unsafe_count = 1;\n    let _ = unsafe_count;\n}\n",
    );
    for mode in [EXACT, DOWN] {
        let v = f.check(&unsafe_rule(mode), &[]);
        assert!(v.is_ok(), "{mode}: {:?}", v.errors);
    }
}

/// Область и `production_only` решают, что считается: тестовый код вне счёта при
/// `production_only`, а без него требует закрепления, как любой файл.
#[test]
fn scope_and_production_only_decide_which_sites_are_counted() {
    let f = Fixture::new();
    f.file("src/a.rs", &sites(1))
        .file(
            "src/inline.rs",
            "pub fn p() {}\n#[cfg(test)]\nmod t {\n    fn x(p: *const u8) -> u8 {\n        unsafe { *p }\n    }\n}\n",
        )
        .file("tests/it.rs", &sites(1));
    let pins = [pin("src/a.rs", 1)];
    for mode in [EXACT, DOWN] {
        let v = f.check(&unsafe_rule(mode), &pins);
        assert!(v.is_ok(), "{mode}: {:?}", v.errors);
    }
    let everywhere = |mode: &str| {
        vec![inventory(
            "r-unsafe",
            "unsafe {",
            &["src/**", "tests/**"],
            false,
            mode,
        )]
    };
    let v = f.check(&everywhere(EXACT), &pins);
    assert_eq!(
        v.errors,
        [
            over("src/inline.rs", EXACT, 0, 1, "line 5"),
            over("tests/it.rs", EXACT, 0, 1, "line 2"),
        ]
    );
}

#[test]
fn a_long_list_of_lines_is_folded() {
    let f = Fixture::new();
    f.file("src/many.rs", &sites(12));
    let v = f.check(&unsafe_rule(EXACT), &[pin("src/many.rs", 11)]);
    assert_eq!(
        v.errors,
        [over(
            "src/many.rs",
            EXACT,
            11,
            12,
            "lines 2, 5, 8, 11, 14, 17, 20, 23, 26, 29, and 2 more"
        )]
    );
}

// --- закрепления привязаны к правилу ---

#[test]
fn pins_of_other_rules_do_not_count_and_rules_keep_separate_inventories() {
    let f = Fixture::new();
    f.file(
        "src/a.rs",
        "pub fn a() {\n    let _ = x.unwrap();\n    unsafe { f() };\n}\n",
    );
    let rules = [
        inventory("r-unsafe", "unsafe {", &["src/**"], true, EXACT),
        inventory("r-unwrap", ".unwrap(", &["src/**"], true, DOWN),
    ];
    let mut other = pin("src/a.rs", 1);
    other.rule = "r-unwrap".to_owned();
    let v = f.check(&rules, &[pin("src/a.rs", 1), other.clone()]);
    assert!(v.is_ok(), "{:?}", v.errors);
    // Закрепление одного правила не покрывает другое.
    let v = f.check(&rules, &[other]);
    assert_eq!(v.errors, [over("src/a.rs", EXACT, 0, 1, "line 3")]);
}

#[test]
fn a_duplicate_pin_is_refused() {
    let f = Fixture::new();
    f.file("src/a.rs", &sites(1));
    for mode in [EXACT, DOWN] {
        let v = f.check(
            &unsafe_rule(mode),
            &[pin("src/a.rs", 1), pin("src/a.rs", 1)],
        );
        assert!(
            v.errors
                .contains(&"src/a.rs: r-unsafe: duplicate allow entry — keep one".to_owned()),
            "{mode}: {:?}",
            v.errors
        );
    }
}

/// Файл, который не разбирается, — ошибка при любом наборе правил; закрепление на него вторую
/// ошибку не добавляет.
#[test]
fn an_unparsable_pinned_file_is_reported_once() {
    let f = Fixture::new();
    f.file("src/a.rs", "pub fn broken( {\n");
    for mode in [EXACT, DOWN] {
        let v = f.check(&unsafe_rule(mode), &[pin("src/a.rs", 1)]);
        assert_eq!(v.errors.len(), 1, "{mode}: {:?}", v.errors);
        assert!(
            v.errors[0].starts_with("src/a.rs: check: cannot parse file"),
            "{mode}"
        );
    }
}

// --- параметры, собранные руками ---

/// Правило, собранное минуя разбор проекции, с негодным режимом, шаблоном или областью — ошибка
/// проверки крейта, а не молчаливый пропуск.
#[test]
fn a_hand_built_rule_with_bad_parameters_is_refused_not_skipped() {
    let f = Fixture::new();
    f.file("src/a.rs", &sites(1));
    for (pattern, scope, mode, reason) in [
        ("unsafe {", &["src/**"][..], "Exact", "parameter `mode`"),
        ("unsafe {", &["src/**"][..], "", "parameter `mode`"),
        (
            "unsafe {",
            &["src/**"][..],
            "ratchet_down",
            "parameter `mode`",
        ),
        ("", &["src/**"][..], EXACT, "parameter `pattern`"),
        ("unsafe {", &[][..], EXACT, "parameter `scope`"),
    ] {
        let rules = [inventory("r-bad", pattern, scope, true, mode)];
        let v = f.check(&rules, &[]);
        assert_eq!(v.errors.len(), 1, "{mode:?}: {:?}", v.errors);
        assert!(
            v.errors[0].starts_with(".: r-bad: invalid measure (") && v.errors[0].contains(reason),
            "{mode:?}: {}",
            v.errors[0]
        );
    }
}
