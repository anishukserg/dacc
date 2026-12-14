//! Пробные крейты для сценариев шага тестов калитки (решение 74, работа
//! w-gate-nextest): общие помощники файлов `gate_nextest*.rs`.

use super::{minimal_crate_files, Run, TempRepo};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// Проходящий тест и падающий.
pub const TWO: &str =
    "#[test]\nfn fine() {}\n\n#[test]\nfn boom() {\n    panic!(\"must be seen\");\n}\n";

/// Пробный крейт для сценария на настоящем `cargo-nextest`: без него сценарий
/// отказывает одной строкой с именем инструмента (`require_tool`).
pub fn probe_real(name: &str, manifest: &str, files: &[(&str, &str)], nextest: &str) -> TempRepo {
    super::tools::require_tool("cargo-nextest");
    probe(name, manifest, files, nextest)
}

/// Пробный крейт: файлы `files` поверх минимального, настройка nextest, если
/// она не пуста. `manifest` дописывается к `Cargo.toml`.
pub fn probe(name: &str, manifest: &str, files: &[(&str, &str)], nextest: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    for (path, text) in minimal_crate_files() {
        if path == "Cargo.toml" {
            repo.write(path, &format!("{text}{manifest}"));
        } else {
            repo.write(path, text);
        }
    }
    for (path, text) in files {
        repo.write(path, text);
    }
    if !nextest.is_empty() {
        repo.write(".config/nextest.toml", nextest);
    }
    repo
}

/// Калитка отказала на шаге тестов.
pub fn refused_at_the_test_step(run: &Run) {
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: cargo nextest run --all-targets"),
        "{}",
        run.output()
    );
}

/// Подставной `cargo-nextest` отвечает на `--version`, как установленный.
pub const FAKE_NEXTEST: &str = "#!/bin/sh\necho 'cargo-nextest 0.0.0'\n";

pub fn script(path: &Path, text: &str) {
    fs::write(path, text).expect("скрипт подмены");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("права подмены");
}

/// Путь программы из PATH теста.
pub fn which(program: &str) -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|dir| dir.join(program))
        .find(|path| path.is_file())
        .unwrap_or_else(|| panic!("{program} не найден в PATH"))
}
