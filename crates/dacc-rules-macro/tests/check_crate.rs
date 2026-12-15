//! `check_crate!()` на настоящем крейте-фикстуре.
//!
//! Макрос — единственный вход проверки в сборку, и сказать о нём что-либо можно
//! только собрав крейт: фикстура — рабочее пространство с `dacc.rules` в корне и
//! членом, чей `lib.rs` вызывает макрос. Ожидаемый текст вердикта тест берёт у
//! самого `dacc-rules` (`check_crate` на каталоге члена), поэтому сборка и
//! калитка печатают одно и то же дословно (§5 технического проекта).
#![expect(clippy::expect_used, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(clippy::format_collect, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 10 мест на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 10 мест на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 10 мест на 2026-12-15")]

use std::fs;
use std::path::Path;
use std::process::Output;

#[path = "support/workspace.rs"]
mod workspace;
use workspace::{assert_builds_quietly, cargo_check, fixture_root, stderr, write_workspace};

const RULES: &str = "# порождено cargo dacc emit rules — не править\n\
                     r-file-size\tfile-lines\tlimit=20,test_limit=40\n";

/// Рабочее пространство с одним членом; `dacc.rules` в корне, если `rules` задан.
/// `lines` — число строк в `member/src/big.rs`.
fn write_fixture(root: &Path, rules: Option<&str>, lines: usize) {
    write_workspace(root, "dacc_rules_macro::check_crate!();\npub mod big;\n");
    write_big(root, lines);
    if let Some(rules) = rules {
        fs::write(root.join("dacc.rules"), rules).expect("dacc.rules записан");
    }
}

/// Файл ровно из `lines` production-строк.
fn write_big(root: &Path, lines: usize) {
    let text: String = (0..lines)
        .map(|i| format!("pub const C{i}: u32 = {i};\n"))
        .collect();
    fs::write(root.join("member/src/big.rs"), text).expect("big.rs записан");
}

fn write_allow(root: &Path, line: &str) {
    fs::write(
        root.join("member/dacc.allow"),
        format!("# порождено cargo dacc emit rules — не править\n{line}\n"),
    )
    .expect("dacc.allow записан");
}

fn assert_refused_with_verdict(root: &Path, output: &Output) -> Vec<String> {
    workspace::assert_refused_with_verdict(root, RULES, output)
}

/// (a) Файл в 30 строк при пределе 20 и без записи долга — сборка падает с
/// точной строкой вердикта.
#[test]
fn an_oversized_file_without_an_entry_fails_the_build() {
    let root = fixture_root("oversized");
    write_fixture(&root, Some(RULES), 30);
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &output);
    assert!(
        expected[0].starts_with("src/big.rs: r-file-size: "),
        "неожиданная строка вердикта: {}",
        expected[0]
    );
    assert!(
        expected[0].contains("30"),
        "в строке нет меры: {}",
        expected[0]
    );
    let _ = fs::remove_dir_all(&root);
}

/// (b) Запись долга с мерой 30 принимает то же нарушение: сборка проходит.
#[test]
fn an_allow_entry_with_the_exact_measure_builds() {
    let root = fixture_root("allowed");
    write_fixture(&root, Some(RULES), 30);
    write_allow(&root, "r-file-size\tsrc/big.rs\t30\tw-split-big");
    let output = cargo_check(&root);
    assert_builds_quietly(&output);
    let _ = fs::remove_dir_all(&root);
}

/// (c) Файл ужался до 25, запись осталась на 30 — строгий храповик требует
/// понизить запись.
#[test]
fn shrinking_below_the_entry_fails_with_the_ratchet_message() {
    let root = fixture_root("ratchet");
    write_fixture(&root, Some(RULES), 25);
    write_allow(&root, "r-file-size\tsrc/big.rs\t30\tw-split-big");
    let output = cargo_check(&root);
    let expected = assert_refused_with_verdict(&root, &output);
    assert!(
        expected[0].contains("30") && expected[0].contains("25"),
        "в сообщении храповика нет ни записанной, ни фактической меры: {}",
        expected[0]
    );
    let _ = fs::remove_dir_all(&root);
}

/// (d) Файл в пределах нормы и записи нет: сборка проходит тихо.
#[test]
fn a_file_within_the_limit_without_an_entry_builds() {
    let root = fixture_root("within");
    write_fixture(&root, Some(RULES), 20);
    let output = cargo_check(&root);
    assert_builds_quietly(&output);
    let _ = fs::remove_dir_all(&root);
}

/// (e) Без `dacc.rules` сборка падает с советом, как его породить.
#[test]
fn a_missing_rules_projection_fails_with_an_actionable_message() {
    let root = fixture_root("no-rules");
    write_fixture(&root, None, 5);
    let output = cargo_check(&root);
    let text = stderr(&output);
    assert!(
        !output.status.success(),
        "без dacc.rules собралось:\n{text}"
    );
    assert!(
        text.contains("error: ")
            && text.contains("dacc.rules")
            && text.contains("cargo dacc emit rules"),
        "нет понятного отказа:\n{text}"
    );
    // Отказ один: макрос не сыплет ошибками на каждый файл.
    let errors = text
        .lines()
        .filter(|line| line.starts_with("error") && !line.starts_with("error: could not compile"))
        .count();
    assert_eq!(errors, 1, "лишние ошибки сборки:\n{text}");
    let _ = fs::remove_dir_all(&root);
}

/// Правка файла записи долга после успешной сборки перезапускает проверку:
/// `include_bytes!` ставит проекцию под отслеживание rustc.
#[test]
fn editing_a_projection_reruns_the_check() {
    let root = fixture_root("tracked");
    write_fixture(&root, Some(RULES), 30);
    write_allow(&root, "r-file-size\tsrc/big.rs\t30\tw-split-big");
    assert_builds_quietly(&cargo_check(&root));
    write_allow(&root, "r-file-size\tsrc/big.rs\t29\tw-split-big");
    let output = cargo_check(&root);
    assert_refused_with_verdict(&root, &output);
    let _ = fs::remove_dir_all(&root);
}

/// Корень вне `src/`: `lib.rs` прямо в каталоге крейта (как у `dacc-doc`). Обходится весь
/// каталог крейта, пути вердикта и записи долга — от него, без префикса `src/`.
#[test]
fn a_root_in_the_crate_directory_walks_the_whole_crate_directory() {
    let root = fixture_root("crate-dir-root");
    write_fixture(&root, Some(RULES), 5);
    fs::remove_dir_all(root.join("member/src")).expect("src убран");
    fs::create_dir_all(root.join("member/deep")).expect("подкаталог создан");
    let manifest = root.join("member/Cargo.toml");
    let mut text = fs::read_to_string(&manifest).expect("манифест прочитан");
    text.push_str("\n[lib]\npath = \"lib.rs\"\n");
    fs::write(&manifest, text).expect("манифест записан");
    fs::write(
        root.join("member/lib.rs"),
        "dacc_rules_macro::check_crate!();\n#[path = \"deep/big.rs\"]\npub mod big;\n",
    )
    .expect("lib.rs записан");
    let big: String = (0..30)
        .map(|i| format!("pub const C{i}: u32 = {i};\n"))
        .collect();
    fs::write(root.join("member/deep/big.rs"), big).expect("big.rs записан");

    let output = cargo_check(&root);
    let text = stderr(&output);
    assert!(!output.status.success(), "нарушение собралось:\n{text}");
    assert!(
        text.contains("error: deep/big.rs: r-file-size: 30 production lines, limit 20"),
        "нет строки вердикта для deep/big.rs:\n{text}"
    );

    fs::write(
        root.join("member/dacc.allow"),
        "# порождено cargo dacc emit rules — не править\nr-file-size\tdeep/big.rs\t30\tw-split-big\n",
    )
    .expect("dacc.allow записан");
    assert_builds_quietly(&cargo_check(&root));
    let _ = fs::remove_dir_all(&root);
}

/// Раскладка пакета: `cargo package` кладёт в каталог крейта `Cargo.toml.orig`,
/// а у рабочей копии его не бывает.
fn mark_as_packaged(root: &Path) {
    fs::write(
        root.join("member/Cargo.toml.orig"),
        "[package]\nname = \"fixture-member\"\n",
    )
    .expect("Cargo.toml.orig записан");
}

/// Упакованный крейт без `dacc.rules` над ним собирается: форму его дерева
/// судит калитка производителя при выпуске, а не сборка потребителя.
#[test]
fn a_packaged_crate_builds_without_the_rules_projection() {
    let root = fixture_root("packaged");
    write_fixture(&root, None, 30);
    mark_as_packaged(&root);
    assert_builds_quietly(&cargo_check(&root));
    let _ = fs::remove_dir_all(&root);
}

/// Упакованный крейт не перепроверяется и при наличии проекции: нарушение
/// производителя не ломает сборку потребителя.
#[test]
fn a_packaged_crate_is_not_judged_even_when_the_projection_is_there() {
    let root = fixture_root("packaged-violating");
    write_fixture(&root, Some(RULES), 30);
    mark_as_packaged(&root);
    assert_builds_quietly(&cargo_check(&root));
    let _ = fs::remove_dir_all(&root);
}

/// Контроль: тот же крейт без `Cargo.toml.orig` и без `dacc.rules` по-прежнему
/// падает с «dacc.rules not found».
#[test]
fn the_same_crate_in_a_source_tree_still_fails_without_the_projection() {
    let root = fixture_root("unpackaged-control");
    write_fixture(&root, None, 30);
    let output = cargo_check(&root);
    let text = stderr(&output);
    assert!(
        !output.status.success(),
        "собралось без dacc.rules:\n{text}"
    );
    assert!(text.contains("dacc.rules not found"), "{text}");
    let _ = fs::remove_dir_all(&root);
}
