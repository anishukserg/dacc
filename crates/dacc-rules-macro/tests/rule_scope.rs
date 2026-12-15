//! Охват правила на настоящих крейтах-фикстурах (работа w-rule-scope, ADR-2026-068): члены, область
//! у мер без собственной области и мера в байтах судятся тем же `check_crate!()` при сборке.
//!
//! Атаки уровня компиляции: правило с `members` роняет сборку только в названном члене, а в
//! другом члене с тем же файлом проходит тихо; два правила `file-lines` с разными областями и
//! пределами живут вместе; предел в байтах роняет файл, длинный строкой, а не строками. Имя члена
//! макрос берёт у cargo (`CARGO_PKG_NAME`), а не из каталога. Строки вердикта тест сверяет
//! литералами.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 4 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 4 места на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 4 места на 2026-12-15")]

use std::fs;
use std::path::Path;

#[path = "support/workspace.rs"]
mod workspace;
use workspace::{
    add_second_member, assert_builds_quietly, cargo_check, cargo_check_package, fixture_root,
    stderr, write_workspace, HEADER,
};

const LIB: &str = "dacc_rules_macro::check_crate!();\npub mod big;\n";

/// Пять строк production-кода: больше трёх, но не больше шести.
const FIVE_LINES: &str =
    "pub fn a() {}\npub fn b() {}\npub fn c() {}\npub fn d() {}\npub fn e() {}\n";

fn write_rules(root: &Path, body: &str) {
    fs::write(root.join("dacc.rules"), format!("{HEADER}{body}")).expect("dacc.rules записан");
}

fn write_file(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().expect("родитель")).expect("каталог создан");
    fs::write(path, text).expect("файл записан");
}

/// Строка ошибки сборки: `error: <вердикт>`.
fn has_error(text: &str, verdict: &str) -> bool {
    text.contains(&format!("error: {verdict}\n"))
}

/// Атака: правило названо для `fixture-second`, а длинный файл лежит в обоих членах. Сборка
/// `fixture-second` падает, сборка `fixture-member` проходит тихо: правило в нём не действует.
/// Контроль: то же правило без `members` роняет оба.
#[test]
fn a_member_limited_rule_fires_only_in_its_member() {
    let root = fixture_root("scope-members");
    write_workspace(&root, LIB);
    add_second_member(&root, LIB);
    write_file(&root, "member/src/big.rs", FIVE_LINES);
    write_file(&root, "second/src/big.rs", FIVE_LINES);
    write_rules(
        &root,
        "r-size\tfile-lines\tlimit=3,test_limit=3,members=fixture-second\n",
    );

    assert_builds_quietly(&cargo_check_package(&root, "fixture-member"));
    let output = cargo_check_package(&root, "fixture-second");
    let text = stderr(&output);
    assert!(!output.status.success(), "нарушение собралось:\n{text}");
    assert!(
        has_error(
            &text,
            "src/big.rs: r-size: 5 production lines, limit 3 — fix the violation or record known debt"
        ),
        "{text}"
    );

    write_rules(&root, "r-size\tfile-lines\tlimit=3,test_limit=3\n");
    let output = cargo_check_package(&root, "fixture-member");
    assert!(!output.status.success(), "{}", stderr(&output));
    let _ = fs::remove_dir_all(&root);
}

/// Правило для нескольких членов действует во всех названных и ни в одном другом.
#[test]
fn a_rule_names_several_members_and_skips_the_rest() {
    let root = fixture_root("scope-members-list");
    write_workspace(&root, LIB);
    add_second_member(&root, LIB);
    write_file(&root, "member/src/big.rs", FIVE_LINES);
    write_file(&root, "second/src/big.rs", FIVE_LINES);
    write_rules(
        &root,
        "r-size\tfile-lines\tlimit=3,test_limit=3,members=fixture-member;fixture-second\n",
    );
    for package in ["fixture-member", "fixture-second"] {
        let output = cargo_check_package(&root, package);
        assert!(!output.status.success(), "{package}: {}", stderr(&output));
    }
    write_rules(
        &root,
        "r-size\tfile-lines\tlimit=3,test_limit=3,members=fixture-other\n",
    );
    let output = cargo_check(&root);
    assert_builds_quietly(&output);
    let _ = fs::remove_dir_all(&root);
}

/// Два правила `file-lines` с разными областями и пределами: общий предел 3 везде, кроме
/// `src/query/**`, где предел 6. Файл каталога `query` длиной 5 строк проходит, такой же файл вне
/// его — нет; 7 строк в `query` — нет.
#[test]
fn two_file_lines_rules_with_different_scopes_and_limits_coexist() {
    let root = fixture_root("scope-two-limits");
    write_workspace(
        &root,
        "dacc_rules_macro::check_crate!();\npub mod query;\npub mod other;\n",
    );
    write_file(&root, "member/src/query.rs", "pub mod plan;\n");
    write_file(&root, "member/src/query/plan.rs", FIVE_LINES);
    write_file(&root, "member/src/other.rs", FIVE_LINES);
    write_rules(
        &root,
        "r-size\tfile-lines\tlimit=3,test_limit=3,scope=**;!src/query/**\n\
         r-size-query\tfile-lines\tlimit=6,test_limit=6,scope=src/query/**\n",
    );

    let output = cargo_check(&root);
    let text = stderr(&output);
    assert!(!output.status.success(), "{text}");
    assert!(
        has_error(
            &text,
            "src/other.rs: r-size: 5 production lines, limit 3 — fix the violation or record known debt"
        ),
        "{text}"
    );
    assert!(!text.contains("src/query/plan.rs"), "{text}");

    write_file(&root, "member/src/other.rs", "pub fn a() {}\n");
    assert_builds_quietly(&cargo_check(&root));

    write_file(
        &root,
        "member/src/query/plan.rs",
        &format!("{FIVE_LINES}pub fn f() {{}}\npub fn g() {{}}\n"),
    );
    let output = cargo_check(&root);
    let text = stderr(&output);
    assert!(!output.status.success(), "{text}");
    assert!(
        has_error(
            &text,
            "src/query/plan.rs: r-size-query: 7 production lines, limit 6 — fix the violation or record known debt"
        ),
        "{text}"
    );
    assert!(!text.contains("r-size:"), "{text}");
    let _ = fs::remove_dir_all(&root);
}

/// Мера в байтах: файл в одну длинную строку проходит предел в строках и падает на пределе в
/// байтах; предел ровно в размер файла проходит. Размер — всего файла, с комментарием.
#[test]
fn a_byte_limit_fails_a_file_that_is_long_in_bytes_not_in_lines() {
    let root = fixture_root("scope-bytes");
    write_workspace(&root, LIB);
    let text = format!("// {}\n", "x".repeat(57));
    assert_eq!(text.len(), 61);
    write_file(&root, "member/src/big.rs", &text);

    write_rules(&root, "r-bytes\tfile-bytes\tlimit=61\n");
    assert_builds_quietly(&cargo_check(&root));

    write_rules(&root, "r-bytes\tfile-bytes\tlimit=60\n");
    let output = cargo_check(&root);
    let stderr = stderr(&output);
    assert!(!output.status.success(), "{stderr}");
    assert!(
        has_error(
            &stderr,
            "src/big.rs: r-bytes: 61 bytes, limit 60 — fix the violation or record known debt"
        ),
        "{stderr}"
    );

    // Та же проверка в строках (файл — одна строка, предел два с корнем) пропускает: предел в байтах — отдельная мера.
    write_rules(&root, "r-lines\tfile-lines\tlimit=2,test_limit=2\n");
    assert_builds_quietly(&cargo_check(&root));
    let _ = fs::remove_dir_all(&root);
}
