//! `check_crate!()` и мера `PatternInventory` на настоящем крейте-фикстуре (работа
//! w-rule-pattern-inventory).
//!
//! Пары «атака — контроль» уровня компиляции: `unsafe {`, которого нет в закреплённом списке
//! `dacc.allow`, роняет сборку с сообщением, где названы файл, правило, шаблон, ожидаемое и
//! найденное числа; то же вхождение при закреплении сборку не роняет. Режим — параметр проекции:
//! убранное вхождение роняет сборку при `exact` и не роняет при `ratchet-down`. Ожидаемый текст
//! вердикта тест берёт у самого `dacc-rules`, как и остальные тесты макроса, а точные строки
//! сверяет литералами.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(clippy::format_collect, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::format_push_string,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use std::fs;
use std::path::Path;

#[path = "support/workspace.rs"]
mod workspace;
use workspace::{
    assert_builds_quietly, assert_refused_with_verdict, cargo_check, fixture_root, write_workspace,
    HEADER,
};

const LIB: &str = "dacc_rules_macro::check_crate!();\npub mod bad;\n";

/// Проекция с правилом: каждый `unsafe {` в `src/` закреплён списком, режим `mode`.
fn rules(mode: &str) -> String {
    format!(
        "{HEADER}r-unsafe\tpattern-inventory\tpattern=unsafe {{,scope=src/**,production_only=true,mode={mode}\n"
    )
}

fn write_rules(root: &Path, text: &str) {
    fs::write(root.join("dacc.rules"), text).expect("dacc.rules записан");
}

fn write_bad(root: &Path, text: &str) {
    fs::write(root.join("member/src/bad.rs"), text).expect("bad.rs записан");
}

/// Закрепления члена: путь от каталога члена и число вхождений.
fn write_pins(root: &Path, pins: &[(&str, usize)]) {
    let entries: String = pins
        .iter()
        .map(|(path, count)| format!("r-unsafe\t{path}\t{count}\tinventory\n"))
        .collect();
    fs::write(root.join("member/dacc.allow"), format!("{HEADER}{entries}"))
        .expect("dacc.allow записан");
}

/// Файл с `n` функциями по одному `unsafe {`; первая строка занята документацией, поэтому
/// вхождения на строках 3, 6, 9, …
fn sites(n: usize) -> String {
    let mut text = String::from("//! Raw reads.\n");
    for i in 1..=n {
        text.push_str(&format!(
            "pub fn f{i}(p: *const u8) -> u8 {{\n    unsafe {{ *p }}\n}}\n"
        ));
    }
    text
}

const NEW_SITE: &str = "remove the new occurrence or record it in the inventory";

/// Сообщение о вхождениях сверх закреплённых в `src/bad.rs`, режим `exact`.
fn over(expected: usize, found: usize, at: &str) -> String {
    let plural = if expected == 1 { "" } else { "s" };
    format!(
        "src/bad.rs: r-unsafe: pattern `unsafe{{`: the inventory expects {expected} occurrence{plural}, found {found} at {at} — {NEW_SITE}"
    )
}

/// Атака: вхождение, которого нет в списке. Контроль: то же вхождение при закреплении. Затем
/// второе вхождение в закреплённом файле — рост, и сборка падает снова.
#[test]
fn an_unsafe_site_outside_the_inventory_fails_the_build_and_a_pinned_one_passes() {
    let root = fixture_root("inventory-attack");
    write_workspace(&root, LIB);
    write_rules(&root, &rules("exact"));
    write_bad(&root, &sites(1));

    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules("exact"), &output);
    assert_eq!(expected, [over(0, 1, "line 3")]);

    write_pins(&root, &[("src/bad.rs", 1)]);
    assert_builds_quietly(&cargo_check(&root));

    write_bad(&root, &sites(2));
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules("exact"), &output);
    assert_eq!(expected, [over(1, 2, "lines 3, 6")]);
    let _ = fs::remove_dir_all(&root);
}

/// Режим — параметр проекции: убранное вхождение роняет сборку при `exact` и не роняет при
/// `ratchet-down`; рост роняет её в обоих режимах.
#[test]
fn a_removed_site_fails_exact_and_passes_ratchet_down_and_growth_fails_both() {
    let root = fixture_root("inventory-modes");
    write_workspace(&root, LIB);
    write_bad(&root, &sites(1));
    write_pins(&root, &[("src/bad.rs", 2)]);

    write_rules(&root, &rules("exact"));
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules("exact"), &output);
    assert_eq!(
        expected,
        ["src/bad.rs: r-unsafe: pattern `unsafe{`: the inventory expects 2 occurrences, found 1 — lower the inventory entry to 1"]
    );

    write_rules(&root, &rules("ratchet-down"));
    assert_builds_quietly(&cargo_check(&root));

    write_bad(&root, &sites(3));
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules("ratchet-down"), &output);
    assert_eq!(
        expected,
        [format!(
            "src/bad.rs: r-unsafe: pattern `unsafe{{`: the inventory allows at most 2 occurrences, found 3 at lines 3, 6, 9 — {NEW_SITE}"
        )]
    );
    let _ = fs::remove_dir_all(&root);
}
