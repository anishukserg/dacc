//! Общая часть тестов ослабления храповика правил (ADR-2026-061 и 068): исходное состояние с
//! хуком commit-msg, путь команды commit и проверки «ослабляет — нужен трейлер», «ужесточает —
//! не нужен». Файлы тестов подключают её через `#[path]` и пишут свои проекции правил.

// Каждый файл тестов пользуется своей частью помощников.
#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(elided_lifetimes_in_paths, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 12 мест на 2026-12-15")]

use crate::common::{self, Run, TempRepo};

pub const TAXONOMY: &str = "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n";
pub const WORK: &str = "dacc_work::work!(\"w-dec\",\n    title: NonEmptyStr::new(\"Решение\"),\n    origin: WorkOrigin::Decision { adr: crate::adr::a_x },\n);\n";
pub const LOCK: &str = "version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"1.0.0\"\n";
pub const HEADER: &str = "# порождено cargo dacc emit rules — не править\n";
pub const ALLOW_PATH: &str = "crates/a/dacc.allow";

/// Список долга члена `a`: один файл с `count` вхождениями.
pub fn allow(count: usize) -> String {
    format!("{HEADER}r-env\tsrc/query/a.rs\t{count}\tw-dec\n")
}

/// Исходное состояние: правило `from`, долг в три вхождения, коммит с хуком commit-msg.
pub fn base(name: &str, from: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-dec.rs", WORK);
    repo.write("Cargo.lock", LOCK);
    // Дерево закрепляет dacc-work 1.0.0 (версия ввода правил): инструмент той же версии.
    repo.set_tool_version("1.0.0");
    repo.write("dacc.toml", "doctest_floor = \"47\"\n");
    repo.write("dacc.rules", from);
    repo.write(ALLOW_PATH, &allow(3));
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

pub fn message(trailer: Option<&str>) -> String {
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    format!("[FEAT](cli): правило\n\nDacc-Work: w-dec\n{extra}")
}

/// Путь команды commit: хук проверяет индекс.
pub fn commit(repo: &TempRepo, trailer: Option<&str>, paths: &[&str]) -> Run {
    let file = repo.outside("message.txt", &message(trailer));
    let mut args = vec![
        "commit",
        "--no-regen",
        "-F",
        file.to_str().expect("путь в UTF-8"),
        "--",
    ];
    args.extend_from_slice(paths);
    repo.tool(&args)
}

/// Что меняет коммит: проекция правил или список долга.
pub enum Change<'a> {
    Rules(&'a str),
    Allow(String),
}

impl Change<'_> {
    fn apply(&self, repo: &TempRepo) -> &'static str {
        match self {
            Change::Rules(text) => {
                repo.write("dacc.rules", text);
                "dacc.rules"
            }
            Change::Allow(text) => {
                repo.write(ALLOW_PATH, text);
                ALLOW_PATH
            }
        }
    }
}

/// Ослабление отказывается без трейлера и с пустой причиной, принимается с причиной; ручка и
/// названные части видны в отказе. `msg-check --range` отказывает так же.
pub fn loosens(name: &str, from: &str, change: &Change, knob: &str, names: &[&str]) {
    let repo = base(&format!("{name}-hook"), from);
    let path = change.apply(&repo);
    for trailer in [None, Some("Dacc-Loosen:"), Some("Dacc-Loosen:   ")] {
        let run = commit(&repo, trailer, &[path]);
        assert_eq!(run.code, 4, "{trailer:?}: {}", run.output());
        let out = run.output();
        assert!(out.contains("loosening-unstated"), "{out}");
        assert!(out.contains(knob), "нет ручки «{knob}»: {out}");
        for named in names {
            assert!(out.contains(named), "нет «{named}»: {out}");
        }
    }
    let run = commit(&repo, Some("Dacc-Loosen: осознанное решение"), &[path]);
    assert_eq!(run.code, 0, "{}", run.output());

    let repo = base(&format!("{name}-range"), from);
    let before = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let path = change.apply(&repo);
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", &message(None)]);
    let run = repo.tool(&["msg-check", "--range", &format!("{before}..HEAD")]);
    assert_eq!(run.code, 1, "{path}: {}", run.output());
    assert!(run.stderr.contains(knob), "{}", run.output());
}

/// Ужесточение принимается без трейлера.
pub fn tightens(name: &str, from: &str, change: &Change) {
    let repo = base(name, from);
    let path = change.apply(&repo);
    let run = commit(&repo, None, &[path]);
    assert_eq!(run.code, 0, "{}", run.output());
}
