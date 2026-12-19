//! Порождённый `derived.rs` без индексации (работа w-derived-indexing):
//! потребитель, запрещающий `clippy::indexing_slicing`, собирает код реестра
//! без исключений lint-ов. Фикстура — крейт с порождённым текстом и заглушками
//! модулей решений; `cargo clippy` идёт по нему с `deny(clippy::indexing_slicing)`
//! и `deny(clippy::arithmetic_side_effects)` на корне крейта.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 7 мест на 2026-12-15")]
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

use dacc_scan::{emit_derived, ScannedSlug, Status};

fn slug(name: &str, status: Status) -> ScannedSlug {
    ScannedSlug {
        slug: name.into(),
        status,
        file: format!("/x/{name}.rs"),
    }
}

/// Каталог фикстуры: в каталоге сборки тестов, а не в TMPDIR.
fn fixture_root(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-scan-derived-indexing")
        .join(format!("{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("src")).expect("каталог фикстуры создан");
    root
}

/// Крейт потребителя: порождённый `derived.rs` подключён в корень, а модули
/// записей, на которые он ссылается, заменены заглушками с тем же видом.
fn write_fixture(root: &Path, decisions: &[ScannedSlug], specs: &[ScannedSlug]) {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("корень репозитория");
    fs::write(
        root.join("Cargo.toml"),
        format!(
            "[package]\nname = \"fixture-consumer\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
             [workspace]\n\n[dependencies]\ndacc-knowledge = {{ path = {} }}\n",
            toml_path(&repo.join("crates/dacc-knowledge")),
        ),
    )
    .expect("манифест записан");
    // Версии зависимостей те же, что у репозитория: сборка идёт без сети.
    fs::copy(repo.join("Cargo.lock"), root.join("Cargo.lock")).expect("Cargo.lock скопирован");
    fs::write(root.join("src/derived.rs"), emit_derived(decisions, specs))
        .expect("derived.rs записан");
    let mut lib = String::from(
        "#![deny(clippy::indexing_slicing)]\n#![deny(clippy::arithmetic_side_effects)]\n\
         #![allow(dead_code)]\n\n\
         pub struct Doc {\n    pub status: ::dacc_knowledge::DocStatus,\n}\n\n",
    );
    for entry in decisions.iter().chain(specs) {
        let ident = entry.slug.replace('-', "_");
        lib.extend([
            "pub mod ",
            &ident,
            " {\n    pub const DECISION: super::Doc = super::Doc { status: ::dacc_knowledge::DocStatus::Active };\n    pub const SPEC: super::Doc = super::Doc { status: ::dacc_knowledge::DocStatus::Active };\n}\n",
        ]);
    }
    lib.push_str("\ninclude!(\"derived.rs\");\n");
    fs::write(root.join("src/lib.rs"), lib).expect("lib.rs записан");
}

/// `cargo <subcommand>` фикстуры без сети. Переменные родительского cargo, git и
/// тест-раннера не утекают (см. `anchor_rerun`).
fn cargo(root: &Path, subcommand: &str) -> Output {
    let mut command = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    for (key, _) in std::env::vars_os() {
        let name = key.to_string_lossy();
        let leaked = name.starts_with("GIT_")
            || name.starts_with("CARGO_PKG_")
            || name.starts_with("CARGO_BIN_")
            || name.starts_with("CARGO_MANIFEST_")
            || name.starts_with("CARGO_ENCODED_")
            || matches!(
                name.as_ref(),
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
    // Каталог сборки общий у фикстур файла: зависимости собираются один раз.
    let shared = Path::new(env!("CARGO_TARGET_TMPDIR")).join("dacc-scan-derived-indexing-target");
    command
        .current_dir(root)
        .env("CARGO_TARGET_DIR", shared)
        // Пустое значение перекрывает и обёртку из .cargo/config.toml дерева: каталог сборки
        // может лежать внутри дерева.
        .env("RUSTC_WORKSPACE_WRAPPER", "")
        .args([subcommand, "--offline", "--color", "never"])
        .output()
        .expect("cargo не запустился")
}

/// Порождённый `derived.rs` с несколькими номерами одной серии собирается под
/// `deny(clippy::indexing_slicing)`: проверка смежности номеров не индексирует.
#[test]
fn derived_code_compiles_under_deny_indexing_slicing() {
    let root = fixture_root("ordinals");
    let decisions = [
        slug("adr-2026-001", Status::Active),
        slug("adr-2026-002", Status::Active),
        slug("adr-2026-003", Status::Active),
    ];
    let specs = [slug("rfc-2026-001", Status::Active)];
    write_fixture(&root, &decisions, &specs);
    let output = cargo(&root, "clippy");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "порождённое не собралось под deny(clippy::indexing_slicing):\n{stderr}"
    );
}

/// Замена индексации не ослабила проверку: пропуск в номерах серии по-прежнему
/// ошибка вычисления константы, а не тихая сборка.
#[test]
fn a_gap_in_the_ordinals_still_breaks_the_build() {
    let root = fixture_root("gap");
    let decisions = [
        slug("adr-2026-001", Status::Active),
        slug("adr-2026-003", Status::Active),
    ];
    write_fixture(&root, &decisions, &[]);
    let output = cargo(&root, "build");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "пропуск в номерах собрался");
    assert!(stderr.contains("is not contiguous"), "{stderr}");
}

/// Путь как строка TOML в кавычках: обратная косая и кавычка экранированы, остальное дословно.
fn toml_path(path: &Path) -> String {
    let text = path.display().to_string();
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}
