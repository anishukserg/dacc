//! `check_crate!()` и ограниченный разрыв шаблона на настоящем крейте-фикстуре (решение 70, работа
//! w-pattern-gap): проекция с разрывом `..N` читается макросом, проглатывание результата через цепочку
//! в том же операторе роняет сборку с каноническим текстом шаблона; файл без такого места собирается
//! тихо; негодный разрыв роняет сборку названной причиной, а не молча перестаёт что-либо ловить.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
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

/// Проекция с правилом: вызов `load()` и `.ok()` в том же операторе, цепочка не длиннее двенадцати.
fn rules(pattern: &str) -> String {
    format!(
        "{HEADER}r-swallow\tforbidden-pattern\tpattern={pattern},scope=src/**,production_only=true\n"
    )
}

const PATTERN: &str = "load ( ) ..12 . ok ( )";

fn write_rules(root: &Path, text: &str) {
    fs::write(root.join("dacc.rules"), text).expect("dacc.rules записан");
}

fn write_bad(root: &Path, text: &str) {
    fs::write(root.join("member/src/bad.rs"), text).expect("bad.rs записан");
}

/// Строки 3 и 4 проглатывают результат (цепочка в 0 и 8 токенов); контроль: `.ok()` в другом
/// операторе, в замыкании и в комментарии.
const BAD: &str = "//! Reads.\npub fn f() {\n    let _ = load().ok();\n    let _ = load().map_err(|e| e).ok();\n    let c = load();\n    let _ = c.ok();\n    let _ = load().map(|r| r.ok());\n    // load().ok()\n}\npub fn load() -> Result<Result<u8, u8>, u8> { Ok(Ok(1)) }\n";

const CLEAN: &str = "//! Calm.\npub fn f() {\n    let c = load();\n    let _ = c.ok();\n    let _ = load().map(|r| r.ok());\n    // load().ok()\n}\npub fn load() -> Result<Result<u8, u8>, u8> { Ok(Ok(1)) }\n";

/// Атака: два проглатывания — сборка падает с текстом вердикта; контроль: чистый файл собирается тихо.
#[test]
fn a_swallow_through_a_chain_fails_the_build_and_a_clean_file_passes() {
    let root = fixture_root("gap-attack");
    write_workspace(&root, LIB);
    write_rules(&root, &rules(PATTERN));
    write_bad(&root, BAD);

    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(PATTERN), &output);
    assert_eq!(
        expected,
        ["src/bad.rs: r-swallow: pattern `load() ..12 .ok()` forbidden at lines 3, 4 — fix the violation or record known debt"]
    );

    write_bad(&root, CLEAN);
    assert_builds_quietly(&cargo_check(&root));
    let _ = fs::remove_dir_all(&root);
}

/// Негодный разрыв в проекции роняет сборку причиной. Одна проба на сборке: макрос не различает
/// причин, а остальные отказы держат юниты `dacc-rules` (`pattern_gap_parse_tests.rs`):
/// `a_gap_at_the_start_or_the_end_of_an_alternative_is_refused` (start of an alternative),
/// `a_number_that_is_not_a_plain_decimal_one_to_sixty_four_is_refused_with_the_reason` (plain
/// decimal).
#[test]
fn a_bad_gap_fails_the_build_with_the_reason() {
    workspace::assert_projection_fails_with(
        "gap-bad-zero",
        LIB,
        &rules("load ( ) ..0 . ok ( )"),
        CLEAN,
        "out of range",
    );
}
