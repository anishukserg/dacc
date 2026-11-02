//! Скан реестра образца и порождение модулей констант в `OUT_DIR` через точки входа
//! фасада: те же два вызова, что у проекта на одном `dacc`. Тело build.rs образца
//! не меняется в пределах major (ADR-2026-076).

use std::{env, path::PathBuf};

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    if let Err(error) = dacc::emit_registry(&manifest, &[manifest.as_path()], &out) {
        println!("cargo::error=dacc: {error}");
        std::process::exit(1);
    }
    if let Err(error) = dacc::emit_markup(&manifest, &[manifest.as_path()], &out) {
        println!("cargo::error=dacc: {error}");
        std::process::exit(1);
    }
}
