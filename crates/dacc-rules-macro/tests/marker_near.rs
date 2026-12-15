//! `check_crate!()` и мера `MarkerNear` на настоящем крейте-фикстуре (работа w-rule-marker-near).
//!
//! Это пары «атака — контроль» уровня компиляции: `unsafe {` без `SAFETY:` рядом роняет сборку с
//! сообщением, где названы файл, строка, правило, шаблон и пометка; та же конструкция с пометкой
//! в комментарии в пределах окна сборку не роняет, а пометка за окном, в строке и в атрибуте —
//! роняет. Известный долг принимает ровно записанное число вхождений без пометки. Ожидаемый текст
//! вердикта тест берёт у самого `dacc-rules`, как и остальные тесты макроса, а точные строки
//! сверяет литералами.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 12 мест на 2026-12-15")]
#![expect(
    clippy::unnecessary_safety_comment,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 3 места на 2026-12-15")]

use std::fs;
use std::path::Path;

#[path = "support/workspace.rs"]
mod workspace;
use workspace::{
    assert_builds_quietly, assert_refused_with_verdict, cargo_check, fixture_root, stderr,
    write_workspace, HEADER,
};

const LIB: &str = "dacc_rules_macro::check_crate!();\npub mod bad;\n";

/// Проекция с правилом: `unsafe {` требует `SAFETY:` в пределах `window` строк.
fn rules(window: usize, production_only: bool) -> String {
    format!(
        "{HEADER}r-safety\tmarker-near\tpattern=unsafe {{,marker=SAFETY:,window={window},scope=src/**,production_only={production_only}\n"
    )
}

fn write_rules(root: &Path, text: &str) {
    fs::write(root.join("dacc.rules"), text).expect("dacc.rules записан");
}

fn write_bad(root: &Path, text: &str) {
    fs::write(root.join("member/src/bad.rs"), text).expect("bad.rs записан");
}

fn write_allow(root: &Path, entries: &str) {
    fs::write(root.join("member/dacc.allow"), format!("{HEADER}{entries}"))
        .expect("dacc.allow записан");
}

/// Что сообщение говорит о вхождениях без пометки.
fn what(window: usize, at: &str) -> String {
    let noun = if window == 1 { "line" } else { "lines" };
    format!("pattern `unsafe{{` without marker `SAFETY:` within {window} {noun} at {at}")
}

/// Сообщение о вхождениях без пометки в `src/bad.rs`, не покрытых долгом.
fn unmarked(window: usize, at: &str) -> String {
    format!(
        "src/bad.rs: r-safety: {} — fix the violation or record known debt",
        what(window, at)
    )
}

const READS_A_POINTER: &str =
    "//! Reads through a raw pointer.\npub fn read(p: *const u8) -> u8 {\n    unsafe { *p }\n}\n";

/// Атака: `unsafe {` без пометки. Контроль: пометка в комментарии в пределах окна. Затем три
/// способа обойти правило, которые не проходят: пометка за окном, в строке и в атрибуте.
#[test]
fn unsafe_without_a_safety_comment_fails_the_build_and_a_marker_within_the_window_passes() {
    let root = fixture_root("marker-attack");
    write_workspace(&root, LIB);
    write_rules(&root, &rules(2, true));
    write_bad(&root, READS_A_POINTER);

    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(2, true), &output);
    assert_eq!(expected, [unmarked(2, "line 3")]);
    let text = stderr(&output);
    assert!(
        text.contains(
            "error: src/bad.rs: r-safety: pattern `unsafe{` without marker `SAFETY:` within 2 lines at line 3"
        ),
        "{text}"
    );

    // Контроль: пометка строчным и блочным комментарием в окне. Документирующий комментарий перед
    // выражением rustc сам считает лишним (`unused_doc_comments`), поэтому здесь его нет.
    for comment in [
        "// SAFETY: the caller passes a valid pointer.",
        "/* SAFETY: the caller passes a valid pointer. */",
    ] {
        write_bad(
            &root,
            &format!("//! Reads through a raw pointer.\npub fn read(p: *const u8) -> u8 {{\n    {comment}\n    unsafe {{ *p }}\n}}\n"),
        );
        assert_builds_quietly(&cargo_check(&root));
    }

    // Пометка за окном: комментарий на строке 3, вхождение на строке 7.
    write_bad(
        &root,
        "//! Reads through a raw pointer.\npub fn read(p: *const u8) -> u8 {\n    // SAFETY: the caller passes a valid pointer.\n    let _a = 1;\n    let _b = 2;\n    let _c = 3;\n    unsafe { *p }\n}\n",
    );
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(2, true), &output);
    assert_eq!(expected, [unmarked(2, "line 7")]);

    // Пометка в строке и в атрибуте — не комментарий.
    for (name, source) in [
        (
            "string",
            "//! Reads through a raw pointer.\npub fn read(p: *const u8) -> u8 {\n    let _s = \"SAFETY: the caller passes a valid pointer.\";\n    unsafe { *p }\n}\n",
        ),
        (
            "doc attribute",
            "//! Reads through a raw pointer.\n#[doc = \"SAFETY: the caller passes a valid pointer.\"]\npub fn read(p: *const u8) -> u8 {\n    unsafe { *p }\n}\n",
        ),
    ] {
        write_bad(&root, source);
        let output = cargo_check(&root);
        let expected = assert_refused_with_verdict(&root, &rules(2, true), &output);
        assert_eq!(expected, [unmarked(2, "line 4")], "{name}");
    }
    let _ = fs::remove_dir_all(&root);
}

/// Окно — параметр проекции: правка числа перезапускает проверку. Тестовый код пропускается при
/// `production_only` и ловится без него.
#[test]
fn the_window_and_production_only_of_the_projection_decide() {
    let root = fixture_root("marker-window");
    write_workspace(&root, LIB);
    // Пометка на строке 3, вхождение на строке 6: расстояние три.
    let far = "//! Reads through a raw pointer.\npub fn read(p: *const u8) -> u8 {\n    // SAFETY: the caller passes a valid pointer.\n    let _a = 1;\n    let _b = 2;\n    unsafe { *p }\n}\n";
    write_bad(&root, far);
    write_rules(&root, &rules(2, true));
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(2, true), &output);
    assert_eq!(expected, [unmarked(2, "line 6")]);

    write_rules(&root, &rules(3, true));
    assert_builds_quietly(&cargo_check(&root));

    write_rules(&root, &rules(0, true));
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(0, true), &output);
    assert_eq!(expected, [unmarked(0, "line 6")]);

    write_bad(
        &root,
        "pub fn prod() {}\n#[cfg(test)]\nmod tests {\n    fn t(p: *const u8) -> u8 {\n        unsafe { *p }\n    }\n}\n",
    );
    write_rules(&root, &rules(2, true));
    assert_builds_quietly(&cargo_check(&root));
    write_rules(&root, &rules(2, false));
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(2, false), &output);
    assert_eq!(expected, [unmarked(2, "line 5")]);
    let _ = fs::remove_dir_all(&root);
}

/// Известный долг — число вхождений без пометки: ровно столько собирается, на одно больше или
/// меньше — нет; вхождение с пометкой в долг не входит.
#[test]
fn known_debt_allows_exactly_n_unmarked_occurrences() {
    let root = fixture_root("marker-known-debt");
    write_workspace(&root, LIB);
    write_rules(&root, &rules(1, true));
    // Три вхождения, у среднего пометка: долг файла — два.
    write_bad(
        &root,
        "pub fn a(p: *const u8) -> u8 {\n    unsafe { *p }\n}\npub fn b(p: *const u8) -> u8 {\n    // SAFETY: valid.\n    unsafe { *p }\n}\npub fn c(p: *const u8) -> u8 {\n    unsafe { *p }\n}\n",
    );

    write_allow(&root, "r-safety\tsrc/bad.rs\t2\tw-ffi\n");
    assert_builds_quietly(&cargo_check(&root));

    write_allow(&root, "r-safety\tsrc/bad.rs\t1\tw-ffi\n");
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(1, true), &output);
    assert_eq!(
        expected,
        [format!(
            "src/bad.rs: r-safety: {} — measure 2 is above the recorded 1; fix the violation",
            what(1, "lines 2, 9")
        )]
    );

    write_allow(&root, "r-safety\tsrc/bad.rs\t3\tw-ffi\n");
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(1, true), &output);
    assert_eq!(
        expected,
        ["src/bad.rs: r-safety: measure 2 is below the recorded 3 — lower the allow entry to 2"]
    );

    write_allow(&root, "");
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &rules(1, true), &output);
    assert_eq!(expected, [unmarked(1, "lines 2, 9")]);
    let _ = fs::remove_dir_all(&root);
}
