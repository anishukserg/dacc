//! Проза вердикта хука (работа w-hook-verdict-prose): отказ внешней калитки —
//! дерева, где лежит свой инструмент, — печатается хуком pre-commit как
//! GATE FAIL с шагом и кодом, а не как GATE OK.

mod common;

use common::TempRepo;
use std::fs;

/// Внешняя калитка дерева: поддельный `dacc-cli`, который на `gate` печатает
/// машинный отказ и выходит с кодом 1.
const FAKE_GATE: &str = r#"fn main() {
    println!("{{\"ok\":false,\"code\":\"step-failed\",\"step\":\"attacks passed 40 at floor 42\",\"exit_code\":1}}");
    std::process::exit(1);
}
"#;

#[test]
fn a_failing_external_gate_is_reported_as_failure() {
    let repo = TempRepo::new("hook-verdict-prose");
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/dacc-cli\"]\n",
    );
    repo.write(
        "crates/dacc-cli/Cargo.toml",
        "[package]\nname = \"dacc-cli\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[[bin]]\nname = \"cargo-dacc\"\npath = \"src/main.rs\"\n",
    );
    repo.write("crates/dacc-cli/src/main.rs", FAKE_GATE);
    let lock = common::clean("cargo")
        .current_dir(&repo.root)
        .args(["generate-lockfile", "--offline"])
        .output()
        .expect("cargo не запустился");
    assert!(
        lock.status.success(),
        "{}",
        String::from_utf8_lossy(&lock.stderr)
    );
    repo.executable(
        "hooks/pre-commit",
        &format!("#!/bin/sh\nexec '{}' hook pre-commit\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    fs::write(repo.path(".git/info/dacc-external-names"), "zzvneshniy\n").expect("список записан");
    repo.git(&["add", "-A"]);

    let output = common::clean("git")
        .current_dir(&repo.root)
        .args(["commit", "-q", "-m", "попытка"])
        .output()
        .expect("git не запустился");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !output.status.success(),
        "коммит прошёл при отказе калитки:\n{text}"
    );
    assert!(
        !text.contains("GATE OK"),
        "отказ напечатан как GATE OK:\n{text}"
    );
    assert!(
        text.contains("GATE FAIL: attacks passed 40 at floor 42 [step-failed]"),
        "{text}"
    );
}
