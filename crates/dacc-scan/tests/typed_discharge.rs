//! Типизированное погашение (решение 62, работа w-typed-discharge): запись
//! известного долга погашается `ByDebt(DebtRef)`. Фикстура — настоящий крейт
//! реестра с build.rs, вызывающим `emit_registry`: открытый долг собирается,
//! закрытый и несуществующий — нет, и сообщение называет долг.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 13 мест на 2026-12-15")]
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

use dacc_scan::rules::scan_rules;

const ADR: &str = r#"
use crate::taxonomy::{channel, Subsystem};
use dacc_core::{nonempty_str, taxon};
use dacc_knowledge::{Breaking, DocStatus};

dacc_knowledge::adr!(
    title: "Прямая передача плана",
    status: DocStatus::Active,
    introduces_norm: false,
    channel: channel::Public,
    subsystems: &[taxon!(Subsystem, Core)],
    context: r"Контекст.",
    decision: r"Решение.",
    trade_offs: &["Плюс: проверка", "Минус: цена"],
    constraints: &["Запрещено нарушать."],
    authors: nonempty_str!["Анищук Сергей"],
    decided_at: dacc_core::date!(2026, 9, 8),
    breaking: Breaking::No,
    code_refs: &[],
    related_rfcs: &[],
);
"#;

const RFC: &str = r#"
use crate::taxonomy::{channel, Subsystem};
use dacc_core::{nonempty_str, taxon};
use dacc_knowledge::DocStatus;

dacc_knowledge::rfc!(
    title: "Слой знания",
    status: DocStatus::Active,
    introduces_norm: false,
    channel: channel::Public,
    target: &[taxon!(Subsystem, Core)],
    goal: r"Цель.",
    input_contract: r"Вход.",
    output_contract: r"Выход.",
    invariants: nonempty_str!["Инвариант."],
    authors: nonempty_str!["Анищук Сергей"],
    decided_at: dacc_core::date!(2026, 9, 8),
    decided_by: &[crate::adr::adr_direct_plan],
);
"#;

const THRUST: &str = "use dacc_core::NonEmptyStr;\n\
    dacc_work::thrust!(\"t-x\", title: NonEmptyStr::new(\"Направление\"), outcome: NonEmptyStr::new(\"Исход\"),);\n";

const SLICE: &str = "use dacc_core::{BlastRadius, NonEmptyStr};\n\
    dacc_work::slice!(\"s-x\", title: NonEmptyStr::new(\"Срез\"), thrust: crate::thrust::t_x,\n\
    outcome: NonEmptyStr::new(\"Исход\"), specification: crate::rfc::rfc_x, max_radius: BlastRadius::Crate,);\n";

const WORK: &str = "use crate::taxonomy::Subsystem;\n\
    use dacc_core::{taxon, BlastRadius, NonEmptyStr};\n\
    use dacc_work::WorkOrigin;\n\
    dacc_work::work!(\"w-x\", title: NonEmptyStr::new(\"Работа\"), slice: crate::slice::s_x,\n\
    origin: WorkOrigin::Decision(crate::adr::adr_direct_plan), taxon: taxon!(Subsystem, Core),\n\
    radius: BlastRadius::Crate, outcome: NonEmptyStr::new(\"Исход\"),);\n";

/// Журнал нужен непустой: одно событие о работе плана.
const JOURNAL: &str =
    "[[events]]\nevent = \"started\"\nwork = \"w-x\"\nat = \"2026-10-09T10:00:00Z\"\n";

/// Правило с одной записью долга, погашаемой долгом продукта.
fn rule(debt: &str) -> String {
    format!(
        "dacc_work::rule!(\"r-no-mod-rs\",\n    origin: crate::adr::adr_direct_plan,\n    \
         measure: dacc_rules::Measure::FileLines {{ limit: 500, test_limit: 1000 }},\n    \
         known: &[dacc_work::Known {{ path: \"src/a.rs\", measure: 600, \
         discharge: dacc_work::DebtDischarge::ByDebt(crate::debt::{debt}) }}],\n);\n"
    )
}

/// Корень фикстуры: реестр `registry/` (крейт и записи) и `dacc.toml` с
/// файлом идентификаторов рядом. Ближайший `dacc.toml` побеждает.
fn fixture(tag: &str, ids: &str, debt: &str) -> PathBuf {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("корень репозитория");
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-scan-typed-discharge")
        .join(format!("{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let registry = root.join("registry");
    for dir in [
        "adr",
        "rfc",
        "thrust",
        "slice",
        "work",
        "obligation",
        "limitation",
        "upgrade",
        "invariant",
        "review",
        "guarantee",
        "level",
        "admission",
        "journal",
        "rule",
    ] {
        fs::create_dir_all(registry.join(dir)).expect("каталог создан");
    }
    fs::write(registry.join("adr/adr-direct-plan.rs"), ADR).expect("решение записано");
    fs::write(registry.join("rule/r-no-mod-rs.rs"), rule(debt)).expect("правило записано");
    for (path, text) in [
        ("rfc/rfc-x.rs", RFC),
        ("thrust/t-x.rs", THRUST),
        ("slice/s-x.rs", SLICE),
        ("work/w-x.rs", WORK),
        ("journal.toml", JOURNAL),
    ] {
        fs::write(registry.join(path), text).expect("запись создана");
    }
    fs::write(root.join("dacc.toml"), "debt_ids = \"debt.ids\"\n").expect("настройка записана");
    fs::write(root.join("debt.ids"), ids).expect("идентификаторы записаны");
    fs::write(
        registry.join("taxonomy.rs"),
        "dacc_core::declare_channels! { Public }\n\
         dacc_core::declare_taxonomy! { Subsystem => [Core], Team => [Core] }\n",
    )
    .expect("таксономия записана");
    fs::write(
        registry.join("Cargo.toml"),
        format!(
            "[package]\nname = \"fixture-registry\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\
             build = \"build.rs\"\n\n[lib]\npath = \"lib.rs\"\n\n[workspace]\n\n[dependencies]\n\
             dacc-core = {{ path = {core} }}\ndacc-knowledge = {{ path = {knowledge} }}\n\
             dacc-work = {{ path = {work} }}\ndacc-rules = {{ path = {rules} }}\n\
             chrono = {{ version = \"0.4.32\", default-features = false, features = [\"std\"] }}\n\n[build-dependencies]\ndacc-scan = {{ path = {scan} }}\n",
            core = toml_path(&repo.join("crates/dacc-core")),
            knowledge = toml_path(&repo.join("crates/dacc-knowledge")),
            work = toml_path(&repo.join("crates/dacc-work")),
            rules = toml_path(&repo.join("crates/dacc-rules")),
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
         \x20   if let Err(error) = dacc_scan::emit_registry(&manifest, &[], &out) {\n\
         \x20       println!(\"cargo::error=dacc: {error}\");\n\
         \x20       std::process::exit(1);\n\
         \x20   }\n\
         }\n",
    )
    .expect("build.rs записан");
    let mut includes = String::new();
    for name in [
        "adr",
        "rfc",
        "derived",
        "plan",
        "journal",
        "commit",
        "debt",
        "workspace",
    ] {
        includes.extend([
            "include!(concat!(env!(\"OUT_DIR\"), \"/",
            name,
            ".rs\"));\n",
        ]);
    }
    fs::write(
        registry.join("lib.rs"),
        format!("#![allow(warnings)]\npub mod taxonomy;\n{includes}"),
    )
    .expect("lib.rs записан");
    root
}

/// `cargo build` фикстуры без сети. Переменные родительского cargo не утекают
/// (см. `anchor_rerun`); каталог сборки общий у всех фикстур файла, чтобы
/// зависимости собирались один раз.
fn cargo_build(root: &Path) -> Output {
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
    let shared = Path::new(env!("CARGO_TARGET_TMPDIR")).join("dacc-scan-typed-discharge-target");
    command
        .current_dir(root.join("registry"))
        .env("CARGO_TARGET_DIR", shared)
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

/// Открытый долг продукта погашает запись: реестр собирается, а проекция
/// называет погашение `debt:<id>`.
#[test]
fn open_product_debt_discharges_a_known_entry() {
    let root = fixture("open", "TD-X\topen\n", "TD_X");
    let built = cargo_build(&root);
    assert!(
        built.status.success(),
        "реестр с открытым долгом не собрался:\n{}",
        stderr(&built)
    );
    let rules = scan_rules(&root.join("registry")).expect("правило отвергнуто");
    assert_eq!(rules[0].known[0].discharge, "debt:TD-X");
}

/// Закрытый долг погашать не может: сборка падает, сообщение называет долг.
#[test]
fn closed_product_debt_breaks_the_registry_build() {
    let root = fixture("closed", "TD-X\tclosed\n", "TD_X");
    let built = cargo_build(&root);
    assert!(!built.status.success(), "реестр с закрытым долгом собрался");
    let text = stderr(&built);
    assert!(
        text.contains("E0080") && text.contains("by the product debt TD-X, which is closed"),
        "сообщение не называет закрытый долг:\n{text}"
    );
}

/// Константы нет в файле идентификаторов: сборка падает, сообщение называет её.
#[test]
fn unknown_product_debt_breaks_the_registry_build() {
    let root = fixture("unknown", "TD-X\topen\n", "TD_NO_SUCH");
    let built = cargo_build(&root);
    assert!(!built.status.success(), "реестр с чужим долгом собрался");
    let text = stderr(&built);
    assert!(
        text.contains("TD_NO_SUCH") && text.contains("debt ids"),
        "сообщение не называет долг и файл идентификаторов:\n{text}"
    );
}

/// Путь как строка TOML в кавычках: обратная косая и кавычка экранированы, остальное дословно.
fn toml_path(path: &Path) -> String {
    let text = path.display().to_string();
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}
