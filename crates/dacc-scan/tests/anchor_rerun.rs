//! Механизм гарантии «документ не отрывается от кода молча»: удаление
//! размеченного кода ломает сборку реестра в том же инкрементальном цикле.
//!
//! Атака doctest в `doc/guarantee_attacks.rs` доказывает лишь E0425 на имени,
//! которого не было никогда. Здесь доказывается сам механизм: фикстура —
//! настоящий крейт реестра с build.rs, вызывающим `emit_anchors`; размеченный
//! код лежит вне крейта, поэтому Cargo узнаёт о его изменении только из
//! объявленных build.rs перезапусков.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 10 мест на 2026-12-15")]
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
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const MARKED: &str = "#[doc_anchor(id = \"fixture-anchor\")]\npub struct Marked;\n";
const UNMARKED: &str = "pub struct Marked;\n";

/// Каталог фикстуры: в каталоге сборки тестов, а не в TMPDIR (TMPDIR может
/// указывать внутрь чужого проекта и чужого `rust-toolchain.toml`).
fn fixture_root(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-scan")
        .join(format!("{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("каталог фикстуры создан");
    root
}

/// Крейт реестра и отдельный каталог «продукта» рядом с ним.
fn write_fixture(root: &Path) {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("корень репозитория");
    let registry = root.join("registry");
    fs::create_dir_all(registry.join("src")).expect("каталог крейта создан");
    fs::create_dir_all(root.join("product/src")).expect("каталог продукта создан");
    fs::write(
        registry.join("Cargo.toml"),
        format!(
            "[package]\nname = \"fixture-registry\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\
             build = \"build.rs\"\n\n[workspace]\n\n[dependencies]\n\
             dacc-core = {{ path = {core} }}\n\n[build-dependencies]\n\
             dacc-scan = {{ path = {scan} }}\n",
            core = toml_path(&repo.join("crates/dacc-core")),
            scan = toml_path(&repo.join("crates/dacc-scan")),
        ),
    )
    .expect("манифест записан");
    // Версии зависимостей те же, что у репозитория: сборка идёт без сети.
    fs::copy(repo.join("Cargo.lock"), registry.join("Cargo.lock")).expect("Cargo.lock скопирован");
    fs::write(
        registry.join("build.rs"),
        "use std::{env, path::PathBuf};\n\
         fn main() {\n\
         \x20   let manifest = PathBuf::from(env::var(\"CARGO_MANIFEST_DIR\").unwrap());\n\
         \x20   let out = PathBuf::from(env::var(\"OUT_DIR\").unwrap());\n\
         \x20   let product = manifest.parent().unwrap().join(\"product/src\");\n\
         \x20   if let Err(error) = dacc_scan::emit_anchors(&[product.as_path()], &out) {\n\
         \x20       println!(\"cargo::error={error}\");\n\
         \x20       std::process::exit(1);\n\
         \x20   }\n\
         }\n",
    )
    .expect("build.rs записан");
    fs::write(
        registry.join("src/lib.rs"),
        "include!(concat!(env!(\"OUT_DIR\"), \"/anchors.rs\"));\n\n\
         /// Ссылка документа на размеченный код — путь к константе.\n\
         pub fn reference() -> &'static str {\n    anchor::fixture_anchor.as_str()\n}\n",
    )
    .expect("lib.rs записан");
    fs::write(root.join("product/src/a.rs"), MARKED).expect("размеченный код записан");
}

/// `cargo build` фикстуры с собственным каталогом сборки и без сети. Переменные
/// родительского cargo, git и тест-раннера не утекают: они направили бы
/// вложенную сборку в чужой каталог сборки, манифест или индекс.
fn cargo_build(root: &Path) -> Output {
    let mut command = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    for (key, _) in std::env::vars_os() {
        let key_text = key.to_string_lossy();
        let leaked = key_text.starts_with("GIT_")
            || key_text.starts_with("CARGO_PKG_")
            || key_text.starts_with("CARGO_BIN_")
            || key_text.starts_with("CARGO_MANIFEST_")
            || key_text.starts_with("CARGO_ENCODED_")
            || matches!(
                key_text.as_ref(),
                "CARGO_CRATE_NAME"
                    | "CARGO_PRIMARY_PACKAGE"
                    | "CARGO_TARGET_TMPDIR"
                    | "CARGO_TARGET_DIR"
                    | "CARGO_MAKEFLAGS"
                    | "RUSTFLAGS"
                    | "RUSTDOCFLAGS"
                    | "RUSTC_WORKSPACE_WRAPPER"
            );
        if leaked {
            command.env_remove(key);
        }
    }
    // RUSTUP_TOOLCHAIN остаётся: фикстура собирается тем же тулчейном, что и
    // сам тест, и не тянет другой из сети.
    command
        .current_dir(root.join("registry"))
        .env("CARGO_TARGET_DIR", root.join("target"))
        // Пустое значение перекрывает и обёртку из .cargo/config.toml дерева: каталог сборки
        // может лежать внутри дерева.
        .env("RUSTC_WORKSPACE_WRAPPER", "")
        .args(["build", "--offline", "--color", "never"])
        .output()
        .expect("cargo не запустился")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Атака на контракт «удаление размеченного кода ломает сборку реестра»:
/// ссылка остаётся, размеченный элемент удалён — следующая сборка в том же
/// каталоге обязана упасть на пропавшей константе, а не пройти по устаревшим
/// порождённым файлам. Контроль: возврат разметки снова даёт зелёную сборку.
#[dacc_derive::doc_anchor(id = "anchor-rerun-enforced")]
#[test]
fn deleting_annotated_code_breaks_the_next_incremental_build() {
    let root = fixture_root("anchor-rerun");
    write_fixture(&root);

    let first = cargo_build(&root);
    assert!(
        first.status.success(),
        "первая сборка фикстуры не прошла:\n{}",
        stderr(&first)
    );

    fs::write(root.join("product/src/a.rs"), UNMARKED).expect("разметка удалена");
    let second = cargo_build(&root);
    assert!(
        !second.status.success(),
        "сборка прошла после удаления размеченного кода: скан не перезапущен, \
         константа устарела\n{}",
        stderr(&second)
    );
    assert!(
        stderr(&second).contains("fixture_anchor"),
        "сборка упала не на пропавшей константе:\n{}",
        stderr(&second)
    );

    fs::write(root.join("product/src/a.rs"), MARKED).expect("разметка возвращена");
    let third = cargo_build(&root);
    assert!(
        third.status.success(),
        "сборка не оправилась после возврата разметки:\n{}",
        stderr(&third)
    );

    let _ = fs::remove_dir_all(&root);
}

/// Путь как строка TOML в кавычках: обратная косая и кавычка экранированы, остальное дословно.
fn toml_path(path: &Path) -> String {
    let text = path.display().to_string();
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}
