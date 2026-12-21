//! `check_crate!()` и атом шаблона на настоящем крейте-фикстуре (решение 70, работа
//! w-pattern-string-literal): проекция со строкой в кавычках в шаблоне читается макросом, литерал,
//! начинающийся с `PILOT_A_`, в позиции аргумента роняет сборку с каноническим текстом шаблона;
//! файл без таких мест собирается тихо; негодный атом роняет сборку названной причиной, а не молча
//! перестаёт что-либо ловить.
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

/// Проекция с правилом: два варианта с атомом по началу; запятая шаблона в проекции — `\,`.
fn rules(pattern: &str) -> String {
    format!(
        "{HEADER}r-env\tforbidden-pattern\tpattern={pattern},scope=src/**,production_only=true\n"
    )
}

const PATTERN: &str = "( \"PILOT_A_\"* | \\, \"PILOT_A_\"*";

fn write_rules(root: &Path, text: &str) {
    fs::write(root.join("dacc.rules"), text).expect("dacc.rules записан");
}

fn write_bad(root: &Path, text: &str) {
    fs::write(root.join("member/src/bad.rs"), text).expect("bad.rs записан");
}

/// Строки 3 и 4 читают ключ (после скобки и после запятой); контроль: чужой префикс, сырая строка
/// вне позиции аргумента и литерал в комментарии.
const BAD: &str = "//! Reads.\npub fn f() {\n    let _ = std::env::var(\"PILOT_A_A\");\n    take(1, \"PILOT_A_B\");\n    let _ = std::env::var(\"OTHER\");\n    let _ = r\"PILOT_A_C\";\n    // take(1, \"PILOT_A_D\")\n}\npub fn take(_: u8, _: &str) {}\n";

const CLEAN: &str = "//! Calm.\npub fn f() {\n    let _ = std::env::var(\"OTHER\");\n    let _ = r\"PILOT_A_C\";\n    let _ = [\"PILOT_A_E\"];\n    // take(1, \"PILOT_A_D\")\n}\n";

/// Атака: два чтения — сборка падает с текстом вердикта; контроль: чистый файл собирается тихо.
#[test]
fn an_atom_in_a_call_argument_fails_the_build_and_a_clean_file_passes() {
    let root = fixture_root("literal-attack");
    write_workspace(&root, LIB);
    write_rules(&root, &rules(PATTERN));
    write_bad(&root, BAD);

    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(PATTERN), &output);
    assert_eq!(
        expected,
        ["src/bad.rs: r-env: pattern `(\"PILOT_A_\"* | ,\"PILOT_A_\"*` forbidden at lines 3, 4 — fix the violation or record known debt"]
    );

    write_bad(&root, CLEAN);
    assert_builds_quietly(&cargo_check(&root));
    let _ = fs::remove_dir_all(&root);
}

/// Негодный атом в проекции роняет сборку причиной. Одна проба на сборке: макрос не различает
/// причин, а остальные отказы держат юниты `dacc-rules` (`pattern_literal_tests.rs`):
/// `another_identifier_directly_before_a_quote_is_refused_naming_it` (identifier),
/// `literals_without_a_value_in_the_file_are_still_refused` (literal),
/// `an_empty_prefix_or_folded_atom_is_refused_and_the_exact_empty_one_is_not` (empty),
/// `a_raw_atom_and_a_plain_atom_with_one_value_are_one_and_the_same` (twice). Остался отказ с
/// двойной экранировкой: он идёт через разбор проекции.
#[test]
fn a_bad_atom_fails_the_build_with_the_reason() {
    workspace::assert_projection_fails_with(
        "literal-bad-escape",
        LIB,
        &rules("\"a\\\\q\""),
        CLEAN,
        "escape",
    );
}
