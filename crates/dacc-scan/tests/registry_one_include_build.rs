//! Один `include!` на реестр, собранный настоящим `cargo build` (решение 76, работа
//! w-registry-one-include): `build.rs` с одним `emit_registry`, без `emit_markup`, и `lib.rs` из
//! одной строки — в прямой форме и в форме на одном фасаде. Файлы разметки там — умолчание
//! `emit_registry`, и собираться они обязаны: сверка перечня в `registry_include.rs` доказывает
//! состав `dacc-registry.rs`, а здесь — что порождённое им компилируется.
//!
//! Образец с обоими вызовами и разметкой кода — `examples/frozen-facade`, член рабочего
//! пространства.

use std::fs;
use std::path::Path;

#[path = "support/registry_build.rs"]
mod registry_build;
use registry_build::{cargo_build, fixture, stderr};
#[path = "support/facade_registry.rs"]
mod facade_registry;
use facade_registry::{facade_fixture, BUILD_RS, ONE_INCLUDE};

const GROUP: &str = "dacc-scan-one-include";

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
    let root = facade_fixture(GROUP, "facade");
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
    let root = facade_fixture(GROUP, "facade-direct-scan");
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
