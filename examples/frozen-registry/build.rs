//! Скан реестра образца и порождение модулей констант в `OUT_DIR`: тот же вызов
//! `emit_registry` и та же разметка, что в `doc/build.rs`. Тело build.rs
//! образца не меняется в пределах major (ADR-2026-076).

use std::{env, path::PathBuf};

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    if let Err(error) = dacc_scan::emit_registry(&manifest, &[manifest.as_path()], &out) {
        println!("cargo::error=dacc: {error}");
        std::process::exit(1);
    }
    if let Err(error) = dacc_scan::anchors::emit_markup(&manifest, &[manifest.as_path()], &out) {
        println!("cargo::error=dacc: {error}");
        std::process::exit(1);
    }
}
