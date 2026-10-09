//! Скан документов DACC и порождение модулей констант — одним вызовом
//! точки входа `dacc_scan::emit_registry` (решение 27). Пишет только в
//! `OUT_DIR`.

use std::{env, path::PathBuf};

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let sources = manifest.parent().unwrap().join("crates/dacc-work/src");
    if let Err(error) = dacc_scan::emit_registry(&manifest, &[sources.as_path()], &out) {
        println!("cargo::error=dacc: {error}");
        std::process::exit(1);
    }
    // Разметка живёт и в тестах инструмента, и в скане: инвариант требует
    // якорь на исполняемый тест, а якорь ратчета известного долга стоит на
    // шаге калитки `rules` в коде инструмента (работа w-file-size-rule).
    let tests = manifest.parent().unwrap().join("crates/dacc-cli/tests");
    let scan = manifest.parent().unwrap().join("crates/dacc-scan/src");
    let scan_tests = manifest.parent().unwrap().join("crates/dacc-scan/tests");
    let cli = manifest.parent().unwrap().join("crates/dacc-cli/src");
    let core = manifest.parent().unwrap().join("crates/dacc-core/src");
    let knowledge = manifest.parent().unwrap().join("crates/dacc-knowledge/src");
    // Один проход по исходникам: якоря и маркеры governed_by, сверенные с
    // реестром решений (работа w-governed-by).
    if let Err(error) = dacc_scan::anchors::emit_markup(
        &manifest,
        &[
            sources.as_path(),
            tests.as_path(),
            scan.as_path(),
            scan_tests.as_path(),
            cli.as_path(),
            core.as_path(),
            knowledge.as_path(),
            manifest.as_path(),
        ],
        &out,
    ) {
        println!("cargo::error=dacc: {error}");
        std::process::exit(1);
    }
}
