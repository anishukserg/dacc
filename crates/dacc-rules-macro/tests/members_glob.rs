//! Члены по шаблону имени на настоящем рабочем пространстве (работа w-members-glob, ADR-2026-070):
//! `check_crate!()` берёт имя члена у cargo (`CARGO_PKG_NAME`) и сверяет его с шаблонами правила.
//!
//! Главный сценарий: правило `members=engine-*`, затем в рабочее пространство добавлен ещё один
//! крейт движка с нарушением. Проекция `dacc.rules` не менялась ни байтом, а новый крейт уже под
//! правилом: сборка падает именно в нём. Обратный случай — `members=*;!engine-*`. Строки вердикта
//! тест сверяет литералами.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 4 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 4 места на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 4 места на 2026-12-15")]

use std::fs;
use std::path::Path;

#[path = "support/workspace.rs"]
mod workspace;
use workspace::{
    add_named_member, assert_builds_quietly, cargo_check_package, fixture_root, stderr,
    write_workspace, HEADER,
};

const LIB: &str = "dacc_rules_macro::check_crate!();\npub mod big;\n";

/// Пять строк production-кода: больше трёх.
const FIVE_LINES: &str =
    "pub fn a() {}\npub fn b() {}\npub fn c() {}\npub fn d() {}\npub fn e() {}\n";

const VIOLATION: &str =
    "src/big.rs: r-size: 5 production lines, limit 3 — fix the violation or record known debt";

fn write_rules(root: &Path, members: &str) -> String {
    let text = format!("{HEADER}r-size\tfile-lines\tlimit=3,test_limit=3,members={members}\n");
    fs::write(root.join("dacc.rules"), &text).expect("dacc.rules записан");
    text
}

/// Член `dir` с пакетом `package`, у которого длинный файл `src/big.rs`.
fn add_long_member(root: &Path, dir: &str, package: &str) {
    add_named_member(root, dir, package, LIB);
    fs::write(root.join(dir).join("src/big.rs"), FIVE_LINES).expect("big.rs записан");
}

fn assert_judged(root: &Path, package: &str) {
    let output = cargo_check_package(root, package);
    let text = stderr(&output);
    assert!(
        !output.status.success(),
        "{package}: нарушение собралось:\n{text}"
    );
    assert!(
        text.contains(&format!("error: {VIOLATION}\n")),
        "{package}: {text}"
    );
}

fn assert_skipped(root: &Path, package: &str) {
    let output = cargo_check_package(root, package);
    assert_builds_quietly(&output);
}

/// Атака: правило названо шаблоном `engine-*`, в рабочее пространство приходит `engine-new` с
/// нарушением. Запись правила (проекция) не менялась — и крейт уже под правилом. `fixture-member`,
/// не крейт движка, правило не судит.
#[test]
fn a_new_engine_crate_is_judged_by_an_engine_pattern_without_touching_the_rule() {
    let root = fixture_root("glob-engine");
    write_workspace(&root, LIB);
    fs::write(root.join("member/src/big.rs"), FIVE_LINES).expect("big.rs записан");
    add_long_member(&root, "ghij", "engine-ghij");
    let rules = write_rules(&root, "engine-*");

    assert_skipped(&root, "fixture-member");
    assert_judged(&root, "engine-ghij");

    add_long_member(&root, "new", "engine-new");
    // Имя целиком, а не подстрока: `legacy-engine-ghij` содержит `engine-`, но крейтом движка не
    // является.
    add_long_member(&root, "legacy", "legacy-engine-ghij");
    assert_eq!(
        fs::read_to_string(root.join("dacc.rules")).expect("dacc.rules"),
        rules,
        "правило менялось"
    );
    assert_judged(&root, "engine-new");
    assert_skipped(&root, "legacy-engine-ghij");
    assert_skipped(&root, "fixture-member");
    let _ = fs::remove_dir_all(&root);
}

/// Обратный случай: `["*", "!engine-*"]` судит всех, кроме крейтов движка. Новый крейт движка
/// под правило не попадает, новый прочий попадает; проекция остаётся той же.
#[test]
fn a_new_crate_is_judged_by_an_all_but_engine_rule_unless_it_is_an_engine_crate() {
    let root = fixture_root("glob-all-but");
    write_workspace(&root, LIB);
    fs::write(root.join("member/src/big.rs"), FIVE_LINES).expect("big.rs записан");
    add_long_member(&root, "ghij", "engine-ghij");
    let rules = write_rules(&root, "*;!engine-*");

    assert_judged(&root, "fixture-member");
    assert_skipped(&root, "engine-ghij");

    add_long_member(&root, "new", "engine-new");
    add_long_member(&root, "app", "app-new");
    add_long_member(&root, "legacy", "legacy-engine-ghij");
    assert_eq!(
        fs::read_to_string(root.join("dacc.rules")).expect("dacc.rules"),
        rules,
        "правило менялось"
    );
    assert_skipped(&root, "engine-new");
    assert_judged(&root, "app-new");
    assert_judged(&root, "legacy-engine-ghij");
    assert_judged(&root, "fixture-member");
    let _ = fs::remove_dir_all(&root);
}

/// Шаблон с `?` и исключением: `engine-???` судит `engine-abc`, но не `engine-ghij`, а
/// исключение главнее включения.
#[test]
fn a_question_mark_and_an_exclusion_pick_members_by_the_name_cargo_gives() {
    let root = fixture_root("glob-question");
    write_workspace(&root, LIB);
    fs::write(root.join("member/src/big.rs"), FIVE_LINES).expect("big.rs записан");
    add_long_member(&root, "abc", "engine-abc");
    add_long_member(&root, "ghij", "engine-ghij");
    add_long_member(&root, "def", "engine-def");
    write_rules(&root, "engine-???;engine-def;!engine-def");
    assert_judged(&root, "engine-abc");
    assert_skipped(&root, "engine-ghij");
    assert_skipped(&root, "engine-def");
    assert_skipped(&root, "fixture-member");
    let _ = fs::remove_dir_all(&root);
}

/// Негодный шаблон в `dacc.rules` роняет сборку, а не отключает правило.
#[test]
fn a_bad_pattern_in_the_projection_fails_the_build() {
    let root = fixture_root("glob-bad");
    write_workspace(&root, LIB);
    write_rules(&root, "engine-**");
    let output = cargo_check_package(&root, "fixture-member");
    let text = stderr(&output);
    assert!(!output.status.success(), "{text}");
    assert!(text.contains("`**`"), "{text}");
    let _ = fs::remove_dir_all(&root);
}
