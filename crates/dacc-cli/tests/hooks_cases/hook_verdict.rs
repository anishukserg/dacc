//! Проза вердикта хука (работа w-hook-verdict-prose): отказ внешней калитки —
//! дерева, где лежит свой инструмент, — печатается хуком pre-commit как
//! GATE FAIL с шагом и кодом, а не как GATE OK.

use crate::common;

use common::TempRepo;
use std::fs;

/// Внешняя калитка дерева: поддельный `dacc-cli`, который на `gate` печатает
/// машинный отказ и выходит с кодом 1.
const FAKE_GATE: &str = r#"fn main() {
    println!("{{\"ok\":false,\"code\":\"step-failed\",\"step\":\"attacks passed 40 at floor 42\",\"exit_code\":1}}");
    std::process::exit(1);
}
"#;

/// Внешняя калитка, которая проходит: машинный вердикт яруса коммита с атаками,
/// профилем тестов и добавочными шагами.
const PASSING_GATE: &str = r#"fn main() {
    println!("{{\"ok\":true,\"passed\":16,\"total\":16,\"attacks\":20,\"tests_profile\":\"fast\",\"tests_skipped\":3,\"binaries_skipped\":20,\"extra_passed\":1,\"extra_total\":1}}");
}
"#;

/// Коммит под хуком pre-commit с внешней калиткой `source`: успех коммита и
/// весь его вывод.
fn commit_with_external_gate(name: &str, source: &str) -> Result<(bool, String), String> {
    let repo = TempRepo::new(name);
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/dacc-cli\"]\n",
    );
    repo.write(
        "crates/dacc-cli/Cargo.toml",
        "[package]\nname = \"dacc-cli\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[[bin]]\nname = \"cargo-dacc\"\npath = \"src/main.rs\"\n",
    );
    repo.write("crates/dacc-cli/src/main.rs", source);
    let lock = common::clean("cargo")
        .current_dir(&repo.root)
        .args(["generate-lockfile", "--offline"])
        .output()
        .map_err(|error| format!("cargo не запустился: {error}"))?;
    if !lock.status.success() {
        return Err(String::from_utf8_lossy(&lock.stderr).into_owned());
    }
    repo.executable(
        "hooks/pre-commit",
        &format!("#!/bin/sh\nexec '{}' hook pre-commit\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    fs::write(repo.path(".git/info/dacc-external-names"), "zzvneshniy\n")
        .map_err(|error| format!("список не записан: {error}"))?;
    repo.git(&["add", "-A"]);

    let output = common::clean("git")
        .current_dir(&repo.root)
        .args(["commit", "-q", "-m", "попытка"])
        .output()
        .map_err(|error| format!("git не запустился: {error}"))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok((output.status.success(), text))
}

#[test]
fn a_failing_external_gate_is_reported_as_failure() {
    let (committed, text) =
        commit_with_external_gate("hook-verdict-prose", FAKE_GATE).expect("коммит не запущен");
    assert!(!committed, "коммит прошёл при отказе калитки:\n{text}");
    assert!(
        !text.contains("GATE OK"),
        "отказ напечатан как GATE OK:\n{text}"
    );
    assert!(
        text.contains("GATE FAIL: attacks passed 40 at floor 42 [step-failed]"),
        "{text}"
    );
}

/// Хук печатает вердикт внешней калитки целиком, как прямой `cargo dacc gate`
/// (работа w-hook-verdict-tests): атаки, профиль тестов и добавочные шаги.
#[test]
fn a_passing_external_gate_is_reported_with_the_whole_verdict() {
    let (committed, text) =
        commit_with_external_gate("hook-verdict-whole", PASSING_GATE).expect("коммит не запущен");
    assert!(committed, "коммит отказан при успехе калитки:\n{text}");
    assert!(
        text.contains("GATE OK (16 of 16; extra 1 of 1; attacks 20; tests: profile fast, skipped tests 3, binaries 20)"),
        "{text}"
    );
}
