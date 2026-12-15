//! `check_crate!()` и мера `RequiredAttr` на настоящем крейте-фикстуре (работа
//! w-rule-required-attr): корень крейта, в котором стоит вызов, обязан нести внутренний атрибут,
//! и сборка без него падает с сообщением, где названы файл, правило и атрибут. Проверяет
//! компилятор (clippy), правило лишь гарантирует, что проверку не выключили — решение 68.
//! Ожидаемый текст вердикта тест берёт у самого `dacc-rules`, а точные строки сверяет литералами.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 3 места на 2026-12-15")]

use std::fs;
use std::path::Path;

#[path = "support/workspace.rs"]
mod workspace;
use workspace::{
    assert_builds_quietly, assert_refused_with_verdict, cargo_check, fixture_root, stderr,
    write_workspace, HEADER,
};

/// Атрибут пилота A: 23 корня крейтов несут его, два — нет.
const UNWRAP: &str = "#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]";
const CALL: &str = "dacc_rules_macro::check_crate!();\n";

/// Проекция с правилом: запятые внутри атрибута экранированы, как их пишет `emit rules`.
fn rules(attr: &str) -> String {
    let escaped = attr.replace(',', "\\,");
    format!("{HEADER}r-unwrap\trequired-attr\tattr={escaped}\n")
}

fn write_rules(root: &Path, attr: &str) {
    fs::write(root.join("dacc.rules"), rules(attr)).expect("dacc.rules записан");
}

fn write_lib(root: &Path, text: &str) {
    fs::write(root.join("member/src/lib.rs"), text).expect("lib.rs записан");
}

fn write_allow(root: &Path, entries: &str) {
    fs::write(root.join("member/dacc.allow"), format!("{HEADER}{entries}"))
        .expect("dacc.allow записан");
}

/// Что вердикт говорит о корне без атрибута `shown` (канонический вид: токены без пробелов).
fn missing(shown: &str) -> String {
    format!(
        "src/lib.rs: r-unwrap: required inner attribute `{shown}` is missing from the crate root — fix the violation or record known debt"
    )
}

const UNWRAP_SHOWN: &str = "#![cfg_attr(not(test),deny(clippy::unwrap_used,clippy::expect_used))]";

/// Атака: корень без атрибута не собирается, и сообщение называет правило и атрибут. Контроль:
/// с атрибутом — собирается, в любой раскладке строк. Затем три обхода, которые не проходят:
/// другой атрибут, атрибут в комментарии и атрибут вложенного модуля.
#[test]
fn a_root_without_the_attribute_fails_the_build_and_with_it_passes() {
    let root = fixture_root("attr-attack");
    write_workspace(&root, CALL);
    write_rules(&root, UNWRAP);

    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(UNWRAP), &output);
    assert_eq!(expected, [missing(UNWRAP_SHOWN)]);
    let text = stderr(&output);
    assert!(
        text.contains(&format!("error: {}", missing(UNWRAP_SHOWN))),
        "{text}"
    );

    // Контроль: атрибут в корне; раскладка пробелов и строк не значит ничего.
    for layout in [
        UNWRAP.to_owned(),
        "#![cfg_attr(\n    not(test),\n    deny(clippy::unwrap_used, clippy::expect_used)\n)]"
            .to_owned(),
        "#![cfg_attr(not(test),deny(clippy::unwrap_used,clippy::expect_used))]".to_owned(),
    ] {
        write_lib(&root, &format!("{layout}\n{CALL}"));
        assert_builds_quietly(&cargo_check(&root));
    }

    // Другой атрибут (обычный `deny` без `cfg_attr`) не засчитывается: подчинения нет.
    for (name, lib) in [
        (
            "plain deny",
            format!("#![deny(clippy::unwrap_used, clippy::expect_used)]\n{CALL}"),
        ),
        ("comment", format!("// {UNWRAP}\n{CALL}")),
        (
            "nested module",
            format!("{CALL}pub mod inner {{\n    {UNWRAP}\n}}\n"),
        ),
    ] {
        write_lib(&root, &lib);
        let output = cargo_check(&root);
        let expected = assert_refused_with_verdict(&root, &rules(UNWRAP), &output);
        assert_eq!(expected, [missing(UNWRAP_SHOWN)], "{name}");
    }
    let _ = fs::remove_dir_all(&root);
}

/// Атрибут — параметр проекции: правка перезапускает проверку, и корень с прежним атрибутом
/// перестаёт годиться.
#[test]
fn editing_the_required_attribute_in_the_projection_reruns_the_check() {
    let root = fixture_root("attr-edit");
    write_workspace(&root, &format!("{UNWRAP}\n{CALL}"));
    write_rules(&root, UNWRAP);
    assert_builds_quietly(&cargo_check(&root));

    write_rules(&root, "#![forbid(unsafe_code)]");
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules("#![forbid(unsafe_code)]"), &output);
    assert_eq!(expected, [missing("#![forbid(unsafe_code)]")]);
    let _ = fs::remove_dir_all(&root);
}

/// Известный долг корня — 1: корень без атрибута с записью собирается; атрибут добавлен, а
/// запись осталась, — устаревшая запись, сборка падает. Храповик двусторонний.
#[test]
fn known_debt_covers_a_missing_attribute_until_it_is_added() {
    let root = fixture_root("attr-known-debt");
    write_workspace(&root, CALL);
    write_rules(&root, UNWRAP);

    write_allow(&root, "r-unwrap\tsrc/lib.rs\t1\tw-unwrap\n");
    assert_builds_quietly(&cargo_check(&root));

    write_lib(&root, &format!("{UNWRAP}\n{CALL}"));
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(UNWRAP), &output);
    assert_eq!(
        expected,
        ["src/lib.rs: r-unwrap: file is within the rule but the allow entry (1) remains — remove the entry"]
    );

    write_allow(&root, "");
    assert_builds_quietly(&cargo_check(&root));
    let _ = fs::remove_dir_all(&root);
}
