//! Рабочее пространство-фикстура с членом, чей `lib.rs` вызывает `check_crate!()`, и сборка его
//! `cargo check`: общая часть тестов макроса.
//!
//! Макрос — единственный вход проверки в сборку, и сказать о нём что-либо можно только собрав
//! крейт. Ожидаемый текст вердикта тест берёт у самого `dacc-rules` (`check_crate` на каталоге
//! члена), поэтому сборка и калитка печатают одно и то же дословно (§5 технического проекта).

// Каждый файл тестов пользуется своей частью помощников.
#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 18 мест на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Первая строка проекций.
pub(crate) const HEADER: &str = "# порождено cargo dacc emit rules — не править\n";

/// Каталог фикстуры — в каталоге сборки тестов, а не в TMPDIR (TMPDIR может указывать внутрь
/// чужого проекта и чужого `rust-toolchain.toml`).
pub(crate) fn fixture_root(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-rules-macro")
        .join(format!("{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("member/src")).expect("каталог фикстуры создан");
    root
}

/// Рабочее пространство с одним членом `member`, чей `src/lib.rs` — `lib_rs`.
pub(crate) fn write_workspace(root: &Path, lib_rs: &str) {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("корень репозитория");
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"member\"]\n",
    )
    .expect("манифест рабочего пространства записан");
    fs::write(
        root.join("member/Cargo.toml"),
        format!(
            "[package]\nname = \"fixture-member\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
             [dependencies]\ndacc-rules-macro = {{ path = {macro_dir:?} }}\n",
            macro_dir = Path::new(env!("CARGO_MANIFEST_DIR")).to_string_lossy(),
        ),
    )
    .expect("манифест члена записан");
    // Версии зависимостей те же, что у репозитория: сборка идёт без сети.
    fs::copy(repo.join("Cargo.lock"), root.join("Cargo.lock")).expect("Cargo.lock скопирован");
    fs::write(root.join("member/src/lib.rs"), lib_rs).expect("lib.rs записан");
}

/// Второй член рабочего пространства `second` (пакет `fixture-second`) с `src/lib.rs` = `lib_rs`;
/// первый — тот, что записал `write_workspace` (пакет `fixture-member`, каталог `member`).
pub(crate) fn add_second_member(root: &Path, lib_rs: &str) {
    fs::create_dir_all(root.join("second/src")).expect("каталог второго члена создан");
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"member\", \"second\"]\n",
    )
    .expect("манифест рабочего пространства записан");
    fs::write(
        root.join("second/Cargo.toml"),
        format!(
            "[package]\nname = \"fixture-second\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
             [dependencies]\ndacc-rules-macro = {{ path = {macro_dir:?} }}\n",
            macro_dir = Path::new(env!("CARGO_MANIFEST_DIR")).to_string_lossy(),
        ),
    )
    .expect("манифест второго члена записан");
    fs::write(root.join("second/src/lib.rs"), lib_rs).expect("lib.rs второго члена записан");
}

/// Ещё один член с произвольным именем пакета `package` в каталоге `dir`, с `src/lib.rs` =
/// `lib_rs`; каталог дописан в `members` манифеста рабочего пространства. Имена членов, которые
/// шаблон `members` правила должен различать (`engine-core`, `engine-new`, `app`), задаёт тест.
pub(crate) fn add_named_member(root: &Path, dir: &str, package: &str, lib_rs: &str) {
    let manifest = root.join("Cargo.toml");
    let text = fs::read_to_string(&manifest).expect("манифест рабочего пространства прочитан");
    let listed = text.replacen("\"]\n", &format!("\", {dir:?}]\n"), 1);
    assert_ne!(listed, text, "в манифесте нет списка members");
    fs::write(&manifest, listed).expect("манифест рабочего пространства записан");
    fs::create_dir_all(root.join(dir).join("src")).expect("каталог члена создан");
    fs::write(
        root.join(dir).join("Cargo.toml"),
        format!(
            "[package]\nname = \"{package}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
             [dependencies]\ndacc-rules-macro = {{ path = {macro_dir:?} }}\n",
            macro_dir = Path::new(env!("CARGO_MANIFEST_DIR")).to_string_lossy(),
        ),
    )
    .expect("манифест члена записан");
    fs::write(root.join(dir).join("src/lib.rs"), lib_rs).expect("lib.rs члена записан");
}

/// `cargo check` фикстуры без сети и с отдельным каталогом сборки. Переменные родительского
/// cargo, git и тест-раннера не утекают: они направили бы вложенную сборку в чужой каталог
/// сборки, манифест или индекс.
pub(crate) fn cargo_check(root: &Path) -> Output {
    cargo_check_with(root, &[])
}

/// То же для одного пакета рабочего пространства: `cargo check -p <пакет>`.
pub(crate) fn cargo_check_package(root: &Path, package: &str) -> Output {
    cargo_check_with(root, &["-p", package])
}

fn cargo_check_with(root: &Path, extra: &[&str]) -> Output {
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
    // RUSTUP_TOOLCHAIN остаётся: фикстура собирается тем же тулчейном, что и сам тест, и не
    // тянет другой из сети.
    command
        .current_dir(root)
        // Свой каталог сборки у каждой фикстуры: у членов рабочего пространства хеш сборки не
        // зависит от абсолютного пути, и общий каталог принимал бы свежую фикстуру за уже
        // собранную.
        .env("CARGO_TARGET_DIR", root.join("target"))
        // Пустое значение перекрывает и обёртку из .cargo/config.toml дерева: каталог сборки
        // может лежать внутри дерева.
        .env("RUSTC_WORKSPACE_WRAPPER", "")
        .args(["check", "--offline", "--color", "never"])
        .args(extra)
        .output()
        .expect("cargo не запустился")
}

pub(crate) fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Вердикт `dacc-rules` на члене фикстуры при проекции правил `rules_text` — то, что макрос
/// обязан напечатать.
pub(crate) fn expected_errors(root: &Path, rules_text: &str) -> Vec<String> {
    let rules = dacc_rules::parse_rules(rules_text).expect("правила разбираются");
    let allow_text = fs::read_to_string(root.join("member/dacc.allow")).unwrap_or_default();
    let allow = dacc_rules::parse_allow(&allow_text).expect("записи разбираются");
    dacc_rules::check_crate(
        &root.join("member"),
        Path::new("src/lib.rs"),
        &rules,
        &allow,
    )
    .errors
}

/// Сборка прошла, а в её выводе нет ни одной строки `warning:` (макрос не пишет предупреждений
/// ни в каком виде).
pub(crate) fn assert_builds_quietly(output: &Output) {
    let text = stderr(output);
    assert!(output.status.success(), "сборка упала:\n{text}");
    assert!(
        !text
            .lines()
            .any(|line| line.trim_start().starts_with("warning:")),
        "в выводе сборки есть предупреждение:\n{text}"
    );
    assert!(
        output.stdout.is_empty(),
        "макрос или сборка пишут в stdout: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// Сборка упала, и каждая ошибка вердикта `dacc-rules` при проекции `rules_text` — отдельная
/// `error: <строка>`, дословно; других ошибок нет.
pub(crate) fn assert_refused_with_verdict(
    root: &Path,
    rules_text: &str,
    output: &Output,
) -> Vec<String> {
    let text = stderr(output);
    assert!(!output.status.success(), "нарушение собралось:\n{text}");
    let expected = expected_errors(root, rules_text);
    assert!(!expected.is_empty(), "фикстура не нарушает правила");
    for line in &expected {
        assert!(
            text.contains(&format!("error: {line}\n")),
            "нет строки вердикта `{line}`:\n{text}"
        );
    }
    let errors = text
        .lines()
        .filter(|line| line.starts_with("error") && !line.starts_with("error: could not compile"))
        .count();
    assert_eq!(errors, expected.len(), "лишние ошибки сборки:\n{text}");
    expected
}

/// Негодная запись в проекции роняет сборку названной причиной: рабочее пространство с `lib_rs`,
/// проекция `rules_text`, чистый `bad.rs` члена; сборка падает, и в её тексте есть `reason`.
pub(crate) fn assert_projection_fails_with(
    tag: &str,
    lib_rs: &str,
    rules_text: &str,
    clean: &str,
    reason: &str,
) {
    let root = fixture_root(tag);
    write_workspace(&root, lib_rs);
    fs::write(root.join("dacc.rules"), rules_text).expect("dacc.rules записан");
    fs::write(root.join("member/src/bad.rs"), clean).expect("bad.rs записан");

    let output = cargo_check(&root);
    assert!(!output.status.success(), "{tag}: {}", stderr(&output));
    let text = stderr(&output);
    assert!(text.contains(reason), "{tag}: no {reason:?}:\n{text}");
    let _ = fs::remove_dir_all(&root);
}
