//! Форма вызова шага deny полного яруса (работа w-test-tools-prereq): подставной
//! `cargo-deny` проходит любые аргументы, поэтому без этого сценария ни один
//! тест не заметил бы, что калитка позвала `cargo deny` не так. Подставной
//! инструмент записывает свой argv; сценарий сверяет его с тем, что строит
//! калитка (`gate/sequence.rs`): подкоманда `deny`, манифест и политика дерева,
//! `--frozen`, `check`.

use crate::common;

use common::{tools, TempRepo};
use std::fs;

#[test]
fn the_deny_step_of_the_full_tier_gets_the_manifest_the_policy_and_frozen_check() {
    let repo = TempRepo::new("gate-deny-argv");
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    tools::require_tool("cargo-nextest");

    let run = repo.tool(&["gate", "--full"]);
    assert_eq!(run.code, 0, "{}", run.output());

    let argv_file = repo.beside(tools::FAKE_TOOLS_DIR).join(tools::DENY_ARGV);
    let argv = fs::read_to_string(&argv_file).unwrap_or_else(|error| {
        panic!("шаг deny не позвал cargo-deny ({error}):\n{}", run.output())
    });
    let root = repo.root.canonicalize().expect("корень сценария");
    let expected = [
        "deny".to_owned(),
        "--manifest-path".to_owned(),
        root.join("Cargo.toml").display().to_string(),
        "--config".to_owned(),
        root.join("deny.toml").display().to_string(),
        "--frozen".to_owned(),
        "check".to_owned(),
    ];
    let got: Vec<&str> = argv.lines().collect();
    assert_eq!(got, expected, "argv шага deny");
}
