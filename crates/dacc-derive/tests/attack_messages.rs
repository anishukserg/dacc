//! Точность атак на разметку `#[doc_anchor]`.
//!
//! Атаки doctest в `src/lib.rs` — обычный `compile_fail` без кода: ошибка
//! `compile_error!` процедурного макроса кода не имеет, и атака проходила бы на
//! любой ошибке компиляции, например на опечатке в самом примере. Здесь та же
//! разметка собирается как настоящий крейт-фикстура, и тест требует точный текст
//! отказа макроса, ровно одну ошибку и контроль, что исправленная разметка
//! собирается.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Итог шага теста: любая ошибка ввода-вывода или сборки роняет тест.
type TestResult<T = ()> = Result<T, Box<dyn Error>>;

/// Каталог фикстуры: в каталоге сборки тестов, а не в TMPDIR (TMPDIR может
/// указывать внутрь чужого проекта и чужого `rust-toolchain.toml`).
fn fixture_root(name: &str) -> TestResult<PathBuf> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-derive")
        .join(format!("{name}-{}", std::process::id()));
    fs::remove_dir_all(&root).unwrap_or_default();
    fs::create_dir_all(root.join("src"))?;
    Ok(root)
}

/// Крейт с путевой зависимостью от `dacc-derive` этого репозитория и одним
/// размеченным элементом.
fn write_fixture(root: &Path, attribute: &str) -> TestResult {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .ok_or("корень репозитория не найден")?;
    fs::write(
        root.join("Cargo.toml"),
        format!(
            "[package]\nname = \"fixture-derive\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
             [workspace]\n\n[dependencies]\ndacc-derive = {{ path = {derive:?} }}\n",
            derive = Path::new(env!("CARGO_MANIFEST_DIR")).to_string_lossy(),
        ),
    )?;
    // Версии зависимостей те же, что у репозитория: сборка идёт без сети.
    fs::copy(repo.join("Cargo.lock"), root.join("Cargo.lock"))?;
    fs::write(
        root.join("src/lib.rs"),
        format!("#[dacc_derive::doc_anchor({attribute})]\npub struct PlanIr;\n"),
    )?;
    Ok(())
}

/// `cargo build` фикстуры с собственным каталогом сборки и без сети. Переменные
/// родительского cargo, git и тест-раннера не утекают: они направили бы
/// вложенную сборку в чужой каталог сборки, манифест или индекс.
fn cargo_build(root: &Path) -> std::io::Result<Output> {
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
        .current_dir(root)
        .env("CARGO_TARGET_DIR", root.join("target"))
        // Пустое значение перекрывает и обёртку из .cargo/config.toml дерева: каталог сборки
        // может лежать внутри дерева.
        .env("RUSTC_WORKSPACE_WRAPPER", "")
        .args(["build", "--offline", "--color", "never"])
        .output()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Собирает крейт-фикстуру с одним размеченным элементом и убирает её каталог.
fn build_anchor(name: &str, attribute: &str) -> TestResult<Output> {
    let root = fixture_root(name)?;
    write_fixture(&root, attribute)?;
    let output = cargo_build(&root)?;
    fs::remove_dir_all(&root).unwrap_or_default();
    Ok(output)
}

/// Атака: сборка падает ровно одной ошибкой с точным текстом макроса. Опечатка
/// в самом примере дала бы другой текст, и атака упала бы вместе с ней.
fn assert_refused_with(output: &Output, message: &str) {
    let text = stderr(output);
    assert!(!output.status.success(), "атака собралась:\n{text}");
    assert!(
        text.contains(&format!("error: {message}\n")),
        "нет отказа макроса `{message}`:\n{text}"
    );
    let errors = text
        .lines()
        .filter(|line| line.starts_with("error") && !line.starts_with("error: could not compile"))
        .count();
    assert_eq!(
        errors, 1,
        "кроме отказа макроса есть другие ошибки:\n{text}"
    );
}

/// Контроль: верная разметка собирается — фикстура сама исправна, и отказы выше
/// принадлежат макросу, а не сборке.
#[test]
fn a_valid_anchor_builds() {
    let output =
        build_anchor("valid", "id = \"plan-ir\", mode = \"snippet\"").expect("фикстура собрана");
    assert!(output.status.success(), "{}", stderr(&output));
}

/// Опечатка в ключе не убирает разметку молча (атака E4).
#[test]
fn a_mistyped_key_is_refused_by_the_macro() {
    let output = build_anchor("key-typo", "idd = \"plan-ir\"").expect("фикстура собрана");
    assert_refused_with(
        &output,
        "unknown anchor key \"idd\"; allowed are id and mode",
    );
}

/// Неизвестный режим не становится молча `ref`.
#[test]
fn an_unknown_mode_is_refused_by_the_macro() {
    let output =
        build_anchor("mode-typo", "id = \"plan-ir\", mode = \"snipet\"").expect("фикстура собрана");
    assert_refused_with(
        &output,
        "anchor mode \"snipet\" is unknown; allowed are ref, embed, snippet",
    );
}

/// Идентификатор, не отображаемый в имя константы, отвергается.
#[test]
fn a_keyword_id_is_refused_by_the_macro() {
    let output = build_anchor("keyword-id", "id = \"type\"").expect("фикстура собрана");
    assert_refused_with(&output, "slug id \"type\" is a Rust keyword");
}

/// Крейт фикстуры с одним элементом под маркером `governed_by`: тот же
/// крейт-фикстура, другой атрибут.
fn write_governed_fixture(root: &Path, arguments: &str) -> TestResult {
    write_fixture(root, "id = \"plan-ir\"")?;
    fs::write(
        root.join("src/lib.rs"),
        format!("#[dacc_derive::governed_by{arguments}]\npub struct PlanIr;\nconst _: PlanIr = PlanIr;\n"),
    )?;
    Ok(())
}

/// Собирает крейт-фикстуру с маркером `governed_by` и убирает её каталог.
fn build_governed(name: &str, arguments: &str) -> TestResult<Output> {
    let root = fixture_root(name)?;
    write_governed_fixture(&root, arguments)?;
    let output = cargo_build(&root)?;
    fs::remove_dir_all(&root).unwrap_or_default();
    Ok(output)
}

/// Контроль: маркер с верным слагом собирается, элемент остаётся прежним.
#[test]
fn a_valid_governed_by_builds() {
    let output = build_governed("governed-valid", "(\"adr-2026-001\")").expect("фикстура собрана");
    assert!(output.status.success(), "{}", stderr(&output));
}

/// Пустые скобки: решение не названо.
#[test]
fn governed_by_without_a_slug_is_refused() {
    let output = build_governed("governed-empty", "()").expect("фикстура собрана");
    assert_refused_with(
        &output,
        "governed_by needs the decision slug, for example governed_by(\"adr-2026-001\")",
    );
}

/// Не строка: число вместо слага.
#[test]
fn governed_by_with_a_number_is_refused() {
    let output = build_governed("governed-number", "(42)").expect("фикстура собрана");
    assert_refused_with(
        &output,
        "governed_by expects the decision slug as a double-quoted string without escapes",
    );
}

/// Строка не формы `adr-YYYY-NNN`.
#[test]
fn governed_by_with_a_non_slug_is_refused() {
    let output = build_governed("governed-shape", "(\"not a slug\")").expect("фикстура собрана");
    assert_refused_with(
        &output,
        "decision slug \"not a slug\" must look like adr-YYYY-NNN: four digits of the year, three of the number",
    );
}
