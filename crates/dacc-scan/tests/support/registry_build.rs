//! Настоящий крейт реестра со снимком рабочего пространства и сборка его `cargo build`: общая
//! часть тестов графа (срез s-workspace-graph). Граф судит компилятор, поэтому проверка — сборка,
//! а не текст порождённого кода: нарушение роняет сборку ошибкой E0080 с сообщением, которое
//! называет член и правило, а чистый снимок собирается.

// Каждый файл тестов пользуется своей частью помощников.
#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 16 мест на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 7 мест на 2026-12-15")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[path = "snapshot_row.rs"]
mod snapshot_row;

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

/// Заголовок снимка, как его пишет `cargo dacc emit workspace`.
pub const HEADER: &str = "# порождено cargo dacc emit workspace — не править\n";

/// Строка снимка: имя, каталог от корня рабочего пространства, откуда линты, build-скрипт и
/// зависимости. Корень цели не нужен ни скану, ни проверке.
pub fn line(name: &str, dir: &str, lints: &str, build: &str, deps: &str) -> String {
    snapshot_row::row(name, dir, [lints, build, deps, "", "yes"])
}

/// Запись `rule!` с мерой и долгом: пары «путь манифеста — мера» с работой `w-x`.
pub fn rule(id: &str, measure: &str, known: &[(&str, usize)]) -> String {
    let mut entries = String::new();
    for (path, count) in known {
        entries.extend([
            "dacc_work::Known { path: \"",
            path,
            "\", measure: ",
            &count.to_string(),
            ", discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_x) },\n",
        ]);
    }
    format!(
        "dacc_work::rule!(\"{id}\",\n    origin: crate::adr::adr_direct_plan,\n    \
         measure: {measure},\n    known: &[{entries}],\n);\n"
    )
}

/// Запись `component!` члена: полноту покрытия судит скан, а запись обязана собираться.
fn component(name: &str) -> String {
    format!(
        "use crate::taxonomy::{{Subsystem, Team}};\nuse dacc_core::taxon;\nuse dacc_work::RulesEntry;\n\n\
         dacc_work::component!(\"c-{name}\",\n    member: crate::workspace::{ident},\n    \
         subsystem: taxon!(Subsystem, Core),\n    owner: taxon!(Team, Core),\n    \
         rules: RulesEntry::Macro,\n);\n",
        ident = name.replace('-', "_")
    )
}

/// Имена членов снимка: первое поле каждой строки без комментариев.
fn members(snapshot: &str) -> Vec<&str> {
    snapshot
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .filter_map(|line| line.split('\t').next())
        .collect()
}

/// Корень фикстуры: реестр `registry/` с настоящим `build.rs` и снимком `workspace.tsv` (если он
/// задан), записью компонента на каждого его члена и заданными записями правил (имя файла →
/// текст). Файл `dacc.toml` рядом нужен, чтобы ближайшая настройка была не репозитория.
pub fn fixture(
    group: &str,
    tag: &str,
    snapshot: Option<&str>,
    rules: &[(&str, String)],
) -> PathBuf {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("корень репозитория");
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(group)
        .join(format!("{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let registry = root.join("registry");
    write_records(&registry, snapshot, rules);
    write_crate(&root, &registry, repo);
    root
}

/// `cargo build` фикстуры без сети. Переменные родительского cargo не утекают; каталог сборки
/// общий у всех фикстур группы, чтобы зависимости собирались один раз.
pub fn cargo_build(group: &str, root: &Path) -> Output {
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
    let shared = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{group}-target"));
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

pub fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Порождённый `plan.rs` без утверждений о классе статуса ограничения, прочитанном из текста
/// (работа w-limitation-status-agreement): от класса зависят только они.
pub(crate) fn without_status_class(plan: &str) -> String {
    plan.lines()
        .filter(|line| !line.contains("limitation_status_class"))
        .collect()
}

/// Скан без компиляции: порождённый `plan.rs`, либо ошибка скана.
pub fn emit(root: &Path) -> Result<String, dacc_scan::ScanError> {
    let out = root.join("out");
    let io = |path: &Path, error: std::io::Error| {
        dacc_scan::ScanError::Io(format!("{}: {error}", path.display()))
    };
    fs::create_dir_all(&out).map_err(|error| io(&out, error))?;
    dacc_scan::emit_registry(&root.join("registry"), &[], &out)?;
    let plan = out.join("plan.rs");
    fs::read_to_string(&plan).map_err(|error| io(&plan, error))
}

/// Путь как строка TOML в кавычках: обратная косая и кавычка экранированы, остальное дословно.
fn toml_path(path: &Path) -> String {
    let text = path.display().to_string();
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Каталоги записей реестра фикстуры и сами записи: решение, спецификация, тяга, срез, работа,
/// журнал, снимок с записями компонентов и записи правил.
fn write_records(registry: &Path, snapshot: Option<&str>, rules: &[(&str, String)]) {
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
        "component",
        "rule",
    ] {
        fs::create_dir_all(registry.join(dir)).expect("каталог создан");
    }
    fs::write(registry.join("adr/adr-direct-plan.rs"), ADR).expect("решение записано");
    for (path, text) in [
        ("rfc/rfc-x.rs", RFC),
        ("thrust/t-x.rs", THRUST),
        ("slice/s-x.rs", SLICE),
        ("work/w-x.rs", WORK),
        ("journal.toml", JOURNAL),
    ] {
        fs::write(registry.join(path), text).expect("запись создана");
    }
    if let Some(text) = snapshot {
        fs::write(registry.join("workspace.tsv"), text).expect("снимок записан");
        for name in members(text) {
            fs::write(
                registry.join("component").join(format!("c-{name}.rs")),
                component(name),
            )
            .expect("запись компонента записана");
        }
    }
    for (name, text) in rules {
        fs::write(registry.join("rule").join(name), text).expect("правило записано");
    }
}

/// Настройка, таксономия, манифест, `build.rs` и `lib.rs` крейта реестра фикстуры.
fn write_crate(root: &Path, registry: &Path, repo: &Path) {
    fs::write(root.join("dacc.toml"), "").expect("настройка записана");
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
             chrono = {{ version = \"0.4.32\", default-features = false, features = [\"std\"] }}\n\n\
             [build-dependencies]\ndacc-scan = {{ path = {scan} }}\n",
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
}
