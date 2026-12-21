//! Профиль тестов яруса коммита как ручка ослабления (ADR-2026-061 и 084, работа
//! w-test-tiers): ввод ключа `commit_test_profile` и смена имени профиля ослабляют (ярус
//! коммита гоняет меньше тестов) и требуют трейлер `Dacc-Loosen`; снятие ключа возвращает
//! все тесты и свободно.

use crate::common;

use common::{Run, TempRepo};

const TAXONOMY: &str = "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n";
const WORK: &str = "dacc_work::work!(\"w-dec\",\n    title: NonEmptyStr::new(\"Решение\"),\n    origin: WorkOrigin::Decision { adr: crate::adr::a_x },\n);\n";
const LOCK: &str = "version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"1.0.0\"\n";

fn toml(profile: Option<&str>) -> String {
    let floor = "doctest_floor = \"47\"\n";
    match profile {
        Some(name) => format!("{floor}commit_test_profile = \"{name}\"\n"),
        None => floor.to_owned(),
    }
}

/// Репозиторий с базовым коммитом, где профиль — `profile`.
fn base(name: &str, profile: Option<&str>) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-dec.rs", WORK);
    repo.write("Cargo.lock", LOCK);
    // Дерево закрепляет dacc-work 1.0.0: инструмент той же версии (ADR-2026-076).
    repo.set_tool_version("1.0.0");
    repo.write("dacc.toml", &toml(profile));
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): база",
        "-m",
        "Dacc-Work: w-dec",
    ]);
    repo
}

/// Коммит `dacc.toml` с профилем `to` поверх базы с профилем `from`.
fn change(
    name: &str,
    from: Option<&str>,
    to: Option<&str>,
    trailer: Option<&str>,
) -> (TempRepo, Run) {
    let repo = base(name, from);
    repo.write("dacc.toml", &toml(to));
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    let file = repo.outside(
        "message.txt",
        &format!("[FEAT](cli): профиль\n\nDacc-Work: w-dec\n{extra}"),
    );
    let message = file.display().to_string();
    let run = repo.tool(&["commit", "--no-regen", "-F", &message, "--", "dacc.toml"]);
    (repo, run)
}

fn loosens(name: &str, from: Option<&str>, to: Option<&str>, knob: &str) {
    let (_, bare) = change(&format!("{name}-bare"), from, to, None);
    assert_eq!(bare.code, 4, "{}", bare.output());
    let out = bare.output();
    assert!(out.contains("loosening-unstated"), "{out}");
    assert!(out.contains(knob), "{out}");
    let (_, stated) = change(
        &format!("{name}-stated"),
        from,
        to,
        Some("Dacc-Loosen: осознанное решение"),
    );
    assert_eq!(stated.code, 0, "{}", stated.output());
}

fn tightens(name: &str, from: Option<&str>, to: Option<&str>) {
    let (_, run) = change(name, from, to, None);
    assert_eq!(run.code, 0, "{}", run.output());
}

#[test]
fn entering_the_commit_test_profile_is_a_loosening() {
    loosens(
        "prof-enter",
        None,
        Some("fast"),
        "commit_test_profile entered (none → fast)",
    );
}

#[test]
fn changing_the_commit_test_profile_is_a_loosening() {
    loosens(
        "prof-change",
        Some("a"),
        Some("b"),
        "commit_test_profile changed (a → b)",
    );
}

#[test]
fn removing_the_commit_test_profile_is_free() {
    tightens("prof-remove", Some("fast"), None);
}
