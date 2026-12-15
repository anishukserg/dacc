//! `check_crate!()` и варианты шаблона на настоящем крейте-фикстуре (решение 70, работа
//! w-pattern-alternation): проекция с `|` и `\|` читается макросом, вхождение любого варианта роняет
//! сборку с каноническим текстом шаблона; файл без вхождений собирается тихо; шаблон с пустым
//! вариантом роняет сборку названной причиной, а не молча перестаёт что-либо ловить.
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
    assert_builds_quietly, assert_refused_with_verdict, cargo_check, fixture_root, stderr,
    write_workspace, HEADER,
};

const LIB: &str = "dacc_rules_macro::check_crate!();\npub mod bad;\n";

/// Проекция с правилом: три варианта, третий со знаком кода `||` (в проекции `\\|`).
fn rules(pattern: &str) -> String {
    format!(
        "{HEADER}r-panics\tforbidden-pattern\tpattern={pattern},scope=src/**,production_only=true\n"
    )
}

const THREE: &str = ".unwrap( | .expect( | a \\\\|\\\\| b";

fn write_rules(root: &Path, text: &str) {
    fs::write(root.join("dacc.rules"), text).expect("dacc.rules записан");
}

fn write_bad(root: &Path, text: &str) {
    fs::write(root.join("member/src/bad.rs"), text).expect("bad.rs записан");
}

const BAD: &str = "//! Panics.\npub fn f(v: Option<u8>, r: Result<u8, ()>, a: bool, b: bool) -> bool {\n    let _ = v.unwrap();\n    let _ = r.expect(\"m\");\n    a || b\n}\n";

const CLEAN: &str = "//! Calm.\npub fn f(v: Option<u8>, a: bool, b: bool) -> bool {\n    let _ = v.unwrap_or(1);\n    a | b\n}\n";

/// Атака: три вхождения трёх вариантов — сборка падает; контроль: чистый файл собирается тихо.
#[test]
fn an_occurrence_of_any_alternative_fails_the_build_and_a_clean_file_passes() {
    let root = fixture_root("alternation-attack");
    write_workspace(&root, LIB);
    write_rules(&root, &rules(THREE));
    write_bad(&root, BAD);

    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(THREE), &output);
    assert_eq!(
        expected,
        ["src/bad.rs: r-panics: pattern `.unwrap( | .expect( | a\\|\\|b` forbidden at lines 3, 4, 5 — fix the violation or record known debt"]
    );

    write_bad(&root, CLEAN);
    assert_builds_quietly(&cargo_check(&root));
    let _ = fs::remove_dir_all(&root);
}

/// Пустой вариант в проекции роняет сборку причиной и подсказкой про `\|`.
#[test]
fn an_empty_alternative_fails_the_build_with_the_reason() {
    let root = fixture_root("alternation-empty");
    write_workspace(&root, LIB);
    write_rules(&root, &rules("a || b"));
    write_bad(&root, CLEAN);

    let output = cargo_check(&root);
    assert!(!output.status.success(), "{}", stderr(&output));
    let text = stderr(&output);
    assert!(
        text.contains("empty alternative") && text.contains("\\|"),
        "{text}"
    );
    let _ = fs::remove_dir_all(&root);
}
