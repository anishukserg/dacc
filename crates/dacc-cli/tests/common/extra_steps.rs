//! Помощники сценариев добавочных шагов калитки (ADR-2026-082, работа
//! w-gate-extra-steps): крейт, на котором калитка проходит, скрипты шагов и
//! запуск калитки.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 6 мест на 2026-12-15")]

use super::{tools, Run, TempRepo};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// Минимальный крейт, где калитка проходит; `toml` — остаток `dacc.toml`.
pub fn project(name: &str, toml: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    for (path, text) in super::minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write("dacc.toml", &format!("doctest_floor = \"0\"\n{toml}"));
    tools::require_tool("cargo-nextest");
    repo
}

/// Исполняемый скрипт в каталоге сценария; возвращает его путь для `dacc.toml`.
pub fn script(repo: &TempRepo, name: &str, body: &str) -> String {
    let path = repo.outside(name, &format!("#!/bin/sh\n{body}\n"));
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("права скрипта");
    path.to_str().expect("путь в UTF-8").to_owned()
}

/// Шаг `name` с командой `command` и ярусом `tier` и, если нужно, остатком ключей.
pub fn step(name: &str, command: &str, tier: &str, rest: &str) -> String {
    format!("step_{name}_command = \"{command}\"\nstep_{name}_tier = \"{tier}\"\n{rest}")
}

pub fn log(repo: &TempRepo, name: &str) -> PathBuf {
    repo.path(&format!("target/gate-tree/extra-{name}.log"))
}

pub fn gate(repo: &TempRepo, args: &[&str]) -> Run {
    let mut all = vec!["gate"];
    all.extend_from_slice(args);
    repo.tool(&all)
}

/// Процесс жив: есть в /proc и не зомби.
pub fn alive(pid: &str) -> bool {
    fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|stat| {
        stat.rsplit_once(')')
            .is_some_and(|(_, rest)| !rest.trim_start().starts_with('Z'))
    })
}
