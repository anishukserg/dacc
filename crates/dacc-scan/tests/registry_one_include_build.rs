//! Один `include!` на реестр, собранный настоящим `cargo build` (решение 76, работа
//! w-registry-one-include): `build.rs` с одним `emit_registry`, без `emit_markup`, и `lib.rs` из
//! одной строки — в прямой форме и в форме на одном фасаде. Файлы разметки там — умолчание
//! `emit_registry`, и собираться они обязаны: сверка перечня в `registry_include.rs` доказывает
//! состав `dacc-registry.rs`, а здесь — что порождённое им компилируется.
//!
//! Образец с обоими вызовами и разметкой кода — `examples/frozen-facade`, член рабочего
//! пространства.

use std::fs;
use std::path::{Path, PathBuf};

#[path = "support/registry_build.rs"]
mod registry_build;
use registry_build::{cargo_build, fixture, stderr};

const GROUP: &str = "dacc-scan-one-include";

const ONE_INCLUDE: &str = "include!(concat!(env!(\"OUT_DIR\"), \"/dacc-registry.rs\"));\n";

/// Прямая форма: зависимости от крейтов слоёв, прежний `emit_registry` и одна строка include.
#[test]
fn a_direct_registry_builds_with_one_emit_registry_and_one_include() {
    let root = fixture(GROUP, "direct", None, &[]);
    fs::write(
        root.join("registry/lib.rs"),
        format!("#![allow(warnings)]\npub mod taxonomy;\n{ONE_INCLUDE}"),
    )
    .expect("lib.rs записан");
    let built = cargo_build(GROUP, &root);
    assert!(built.status.success(), "{}", stderr(&built));
}

/// Форма на одном фасаде: единственная зависимость `dacc`, `dacc::emit_registry`, записи
/// `dacc::…` и одна строка include. Файлы разметки — умолчание, и они собираются.
#[test]
fn a_facade_registry_builds_with_one_emit_registry_and_one_include() {
    let root = facade_fixture("facade");
    let built = cargo_build(GROUP, &root);
    assert!(built.status.success(), "{}", stderr(&built));
    let manifest = fs::read_to_string(root.join("registry/Cargo.toml")).expect("манифест");
    for layer in [
        "dacc-core",
        "dacc-knowledge",
        "dacc-work",
        "dacc-scan",
        "dacc-rules",
    ] {
        assert!(
            !manifest.contains(layer),
            "фикстура зависит от {layer}: {manifest}"
        );
    }
}

/// Атака: в форме фасада тот же реестр, порождённый прямым `dacc_scan::emit_registry`, не
/// собирается — порождённый код называет `dacc_core`, а у реестра такой зависимости нет. Это
/// держит различие двух точек входа: выбор режима — точка входа, а не догадка по манифесту.
#[test]
fn a_facade_registry_scanned_by_the_direct_entry_point_does_not_build() {
    let root = facade_fixture("facade-direct-scan");
    let registry = root.join("registry");
    fs::write(
        registry.join("build.rs"),
        BUILD_RS.replace("dacc::emit_registry", "dacc_scan::emit_registry"),
    )
    .expect("build.rs записан");
    let manifest = fs::read_to_string(registry.join("Cargo.toml")).expect("манифест");
    let scan = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::write(
        registry.join("Cargo.toml"),
        manifest.replace(
            "[build-dependencies]\n",
            &format!("[build-dependencies]\ndacc-scan = {{ path = {scan:?} }}\n"),
        ),
    )
    .expect("манифест записан");
    let built = cargo_build(GROUP, &root);
    assert!(
        !built.status.success(),
        "прямой скан собрал реестр на одном фасаде"
    );
    let text = stderr(&built);
    assert!(text.contains("dacc_core"), "{text}");
}

const BUILD_RS: &str = "use std::{env, path::PathBuf};\n\
    fn main() {\n\
    \x20   let manifest = PathBuf::from(env::var(\"CARGO_MANIFEST_DIR\").unwrap());\n\
    \x20   let out = PathBuf::from(env::var(\"OUT_DIR\").unwrap());\n\
    \x20   if let Err(error) = dacc::emit_registry(&manifest, &[], &out) {\n\
    \x20       println!(\"cargo::error=dacc: {error}\");\n\
    \x20       std::process::exit(1);\n\
    \x20   }\n\
    }\n";

/// Записи минимального реестра на одном фасаде: решение, спецификация, направление, срез и работа.
const RECORDS: [(&str, &str); 5] = [
    (
        "adr/adr-direct-plan.rs",
        "use crate::taxonomy::{channel, Subsystem};\n\
         use dacc::{nonempty_str, taxon, Breaking, DocStatus};\n\n\
         dacc::adr!(\n\
         \x20   title: \"Прямая передача плана\",\n\
         \x20   status: DocStatus::Active,\n\
         \x20   introduces_norm: false,\n\
         \x20   channel: channel::Public,\n\
         \x20   subsystems: &[taxon!(Subsystem, Core)],\n\
         \x20   context: r\"Контекст.\",\n\
         \x20   decision: r\"Решение.\",\n\
         \x20   trade_offs: &[\"Плюс: проверка\", \"Минус: цена\"],\n\
         \x20   constraints: &[\"Запрещено нарушать.\"],\n\
         \x20   authors: nonempty_str![\"Автор\"],\n\
         \x20   decided_at: dacc::date!(2026, 9, 8),\n\
         \x20   breaking: Breaking::No,\n\
         \x20   code_refs: &[],\n\
         \x20   related_rfcs: &[],\n\
         );\n",
    ),
    (
        "rfc/rfc-x.rs",
        "use crate::taxonomy::{channel, Subsystem};\n\
         use dacc::{nonempty_str, taxon, DocStatus};\n\n\
         dacc::rfc!(\n\
         \x20   title: \"Слой знания\",\n\
         \x20   status: DocStatus::Active,\n\
         \x20   introduces_norm: false,\n\
         \x20   channel: channel::Public,\n\
         \x20   target: &[taxon!(Subsystem, Core)],\n\
         \x20   goal: r\"Цель.\",\n\
         \x20   input_contract: r\"Вход.\",\n\
         \x20   output_contract: r\"Выход.\",\n\
         \x20   invariants: nonempty_str![\"Инвариант.\"],\n\
         \x20   authors: nonempty_str![\"Автор\"],\n\
         \x20   decided_at: dacc::date!(2026, 9, 8),\n\
         \x20   decided_by: &[crate::adr::adr_direct_plan],\n\
         );\n",
    ),
    (
        "thrust/t-x.rs",
        "use dacc::NonEmptyStr;\n\
         dacc::thrust!(\"t-x\", title: NonEmptyStr::new(\"Направление\"), outcome: NonEmptyStr::new(\"Исход\"),);\n",
    ),
    (
        "slice/s-x.rs",
        "use dacc::{BlastRadius, NonEmptyStr};\n\
         dacc::slice!(\"s-x\", title: NonEmptyStr::new(\"Срез\"), thrust: crate::thrust::t_x,\n\
         outcome: NonEmptyStr::new(\"Исход\"), specification: crate::rfc::rfc_x, max_radius: BlastRadius::Crate,);\n",
    ),
    (
        "work/w-x.rs",
        "use crate::taxonomy::Subsystem;\n\
         use dacc::{taxon, BlastRadius, NonEmptyStr, WorkOrigin};\n\
         dacc::work!(\"w-x\", title: NonEmptyStr::new(\"Работа\"), slice: crate::slice::s_x,\n\
         origin: WorkOrigin::Decision(crate::adr::adr_direct_plan), taxon: taxon!(Subsystem, Core),\n\
         radius: BlastRadius::Crate, outcome: NonEmptyStr::new(\"Исход\"),);\n",
    ),
];

/// Реестр на одном фасаде во временном каталоге: зависимости только `dacc` и `chrono`, build.rs с
/// одним `dacc::emit_registry`, `lib.rs` из одной строки include.
fn facade_fixture(tag: &str) -> PathBuf {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("корень репозитория");
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(GROUP)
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
    ] {
        fs::create_dir_all(registry.join(dir)).expect("каталог создан");
    }
    for (path, text) in RECORDS {
        fs::write(registry.join(path), text).expect("запись создана");
    }
    fs::write(
        registry.join("journal.toml"),
        "[[events]]\nevent = \"started\"\nwork = \"w-x\"\nat = \"2026-10-09T10:00:00Z\"\n",
    )
    .expect("журнал записан");
    fs::write(root.join("dacc.toml"), "").expect("настройка записана");
    fs::write(
        registry.join("taxonomy.rs"),
        "dacc::declare_channels! { Public }\n\
         dacc::declare_taxonomy! { Subsystem => [Core], Team => [Core] }\n",
    )
    .expect("таксономия записана");
    fs::write(
        registry.join("Cargo.toml"),
        format!(
            "[package]\nname = \"fixture-facade\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\
             build = \"build.rs\"\n\n[lib]\npath = \"lib.rs\"\n\n[workspace]\n\n[dependencies]\n\
             dacc = {{ path = {facade:?} }}\n\
             chrono = {{ version = \"0.4.32\", default-features = false, features = [\"std\"] }}\n\n\
             [build-dependencies]\ndacc = {{ path = {facade:?} }}\n",
            facade = repo.join("crates/dacc"),
        ),
    )
    .expect("манифест записан");
    // Версии зависимостей те же, что у репозитория: сборка идёт без сети.
    fs::copy(repo.join("Cargo.lock"), registry.join("Cargo.lock")).expect("Cargo.lock скопирован");
    fs::write(registry.join("build.rs"), BUILD_RS).expect("build.rs записан");
    fs::write(
        registry.join("lib.rs"),
        format!("#![allow(warnings)]\npub mod taxonomy;\n{ONE_INCLUDE}"),
    )
    .expect("lib.rs записан");
    root
}
