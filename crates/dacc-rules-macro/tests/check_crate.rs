//! `check_crate!()` на настоящем крейте-фикстуре.
//!
//! Макрос — единственный вход проверки в сборку, и сказать о нём что-либо можно
//! только собрав крейт: фикстура — рабочее пространство с `dacc.rules` в корне и
//! членом, чей `lib.rs` вызывает макрос. Ожидаемый текст вердикта тест берёт у
//! самого `dacc-rules` (`check_crate` на каталоге члена), поэтому сборка и
//! калитка печатают одно и то же дословно (§5 технического проекта).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Instant;

const RULES: &str = "# порождено cargo dacc emit rules — не править\n\
                     r-file-size\tfile-lines\tlimit=20,test_limit=40\n";

/// Каталог фикстуры — в каталоге сборки тестов, а не в TMPDIR (TMPDIR может
/// указывать внутрь чужого проекта и чужого `rust-toolchain.toml`).
fn fixture_root(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-rules-macro")
        .join(format!("{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("member/src")).expect("каталог фикстуры создан");
    root
}

/// Рабочее пространство с одним членом; `dacc.rules` в корне, если `rules` задан.
/// `lines` — число строк в `member/src/big.rs`.
fn write_fixture(root: &Path, rules: Option<&str>, lines: usize) {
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
            macro_dir = Path::new(env!("CARGO_MANIFEST_DIR")),
        ),
    )
    .expect("манифест члена записан");
    // Версии зависимостей те же, что у репозитория: сборка идёт без сети.
    fs::copy(repo.join("Cargo.lock"), root.join("Cargo.lock")).expect("Cargo.lock скопирован");
    fs::write(
        root.join("member/src/lib.rs"),
        "dacc_rules_macro::check_crate!();\npub mod big;\n",
    )
    .expect("lib.rs записан");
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

/// `cargo check` фикстуры без сети и с отдельным каталогом сборки. Переменные
/// родительского cargo, git и тест-раннера не утекают: они направили бы
/// вложенную сборку в чужой каталог сборки, манифест или индекс.
fn cargo_check(root: &Path) -> Output {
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
    let started = Instant::now();
    let output = command
        .current_dir(root)
        // Свой каталог сборки у каждой фикстуры: у членов рабочего пространства
        // хеш сборки не зависит от абсолютного пути, и общий каталог принимал бы
        // свежую фикстуру за уже собранную.
        .env("CARGO_TARGET_DIR", root.join("target"))
        .args(["check", "--offline", "--color", "never"])
        .output()
        .expect("cargo не запустился");
    eprintln!("cargo check фикстуры: {:?}", started.elapsed());
    output
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Вердикт `dacc-rules` на члене фикстуры — то, что макрос обязан напечатать.
fn expected_errors(root: &Path) -> Vec<String> {
    let rules = dacc_rules::parse_rules(RULES).expect("правила разбираются");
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

/// Сборка прошла, а в её выводе нет ни одной строки `warning:` (макрос не
/// пишет предупреждений ни в каком виде).
fn assert_builds_quietly(output: &Output) {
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

/// Сборка упала, и каждая ошибка вердикта `dacc-rules` — отдельная
/// `error: <строка>`, дословно; других ошибок нет.
fn assert_refused_with_verdict(root: &Path, output: &Output) -> Vec<String> {
    let text = stderr(output);
    assert!(!output.status.success(), "нарушение собралось:\n{text}");
    let expected = expected_errors(root);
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
