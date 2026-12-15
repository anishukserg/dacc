//! Добавочные шаги калитки как ручка ослабления (ADR-2026-082, работа
//! w-gate-extra-steps): ключи шагов и закреплённые версии под защитой. Убранный
//! шаг, новая команда, пониженный ярус, больший или снятый тайм-аут и изменённая
//! или снятая версия ослабляют и требуют трейлер `Dacc-Loosen`; добавление шага,
//! повышение яруса, меньший тайм-аут и новая закреплённая версия ужесточают.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(elided_lifetimes_in_paths, reason = "LINT-DEBT: 5 мест на 2026-12-15")]

mod common;

use common::{Run, TempRepo};

const TAXONOMY: &str = "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n";
const WORK: &str = "dacc_work::work!(\"w-dec\",\n    title: NonEmptyStr::new(\"Решение\"),\n    origin: WorkOrigin::Decision { adr: crate::adr::a_x },\n);\n";
const LOCK: &str = "version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"1.0.0\"\n";

/// Шаг `a` с ярусом, командой и необязательными ключами `rest`; пустой `rest`
/// у `None` — без шага.
fn toml(step: Option<(&str, &str, &str)>) -> String {
    let floor = "doctest_floor = \"47\"\n";
    match step {
        None => floor.to_owned(),
        Some((command, tier, rest)) => format!(
            "{floor}extra_steps = \"a\"\nstep_a_command = \"{command}\"\nstep_a_tier = \"{tier}\"\n{rest}"
        ),
    }
}

/// Шаг: команда, ярус и остальные ключи.
type Step<'a> = Option<(&'a str, &'a str, &'a str)>;

/// Репозиторий с базовым коммитом, где объявлен шаг `step`.
fn base(name: &str, step: Step) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-dec.rs", WORK);
    repo.write("Cargo.lock", LOCK);
    // Дерево закрепляет dacc-work 1.0.0: инструмент той же версии (ADR-2026-076).
    repo.set_tool_version("1.0.0");
    repo.write("dacc.toml", &toml(step));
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

/// Коммит `dacc.toml` с шагом `to` поверх базы с шагом `from`.
fn change(name: &str, from: Step, to: Step, trailer: Option<&str>) -> Run {
    let repo = base(name, from);
    repo.write("dacc.toml", &toml(to));
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    let file = repo.outside(
        "message.txt",
        &format!("[FEAT](cli): шаги калитки\n\nDacc-Work: w-dec\n{extra}"),
    );
    repo.tool(&[
        "commit",
        "--no-regen",
        "-F",
        file.to_str().expect("путь в UTF-8"),
        "--",
        "dacc.toml",
    ])
}

/// Без трейлера — отказ `loosening-unstated` с ручкой `knob`; с трейлером — коммит.
fn loosens(name: &str, from: Step, to: Step, knob: &str) {
    let run = change(&format!("{name}-bare"), from, to, None);
    assert_eq!(run.code, 4, "{}", run.output());
    let out = run.output();
    assert!(out.contains("loosening-unstated"), "{out}");
    assert!(out.contains(knob), "{out}");
    let run = change(
        &format!("{name}-stated"),
        from,
        to,
        Some("Dacc-Loosen: проверка шага заменена осознанно"),
    );
    assert_eq!(run.code, 0, "{}", run.output());
}

fn tightens(name: &str, from: Step, to: Step) {
    let run = change(name, from, to, None);
    assert_eq!(run.code, 0, "{}", run.output());
}

const STEP: Step = Some((
    "true",
    "land",
    "step_a_timeout = \"60\"\nstep_a_version = \"tool 1\"\n",
));

#[test]
fn a_removed_step_is_a_loosening() {
    loosens("extra-removed", STEP, None, "extra step `a` removed");
}

#[test]
fn a_changed_command_is_a_loosening() {
    let to = Some((
        "echo ok",
        "land",
        "step_a_timeout = \"60\"\nstep_a_version = \"tool 1\"\n",
    ));
    loosens("extra-command", STEP, to, "extra step `a` command changed");
}

#[test]
fn a_lowered_tier_is_a_loosening() {
    let to = Some((
        "true",
        "nightly",
        "step_a_timeout = \"60\"\nstep_a_version = \"tool 1\"\n",
    ));
    loosens(
        "extra-tier",
        STEP,
        to,
        "extra step `a` tier lowered (land → nightly)",
    );
}

#[test]
fn a_longer_or_removed_timeout_is_a_loosening() {
    let longer = Some((
        "true",
        "land",
        "step_a_timeout = \"61\"\nstep_a_version = \"tool 1\"\n",
    ));
    loosens(
        "extra-longer",
        STEP,
        longer,
        "extra step `a` timeout raised (60 s → 61 s)",
    );
    let none = Some(("true", "land", "step_a_version = \"tool 1\"\n"));
    loosens(
        "extra-unlimited",
        STEP,
        none,
        "extra step `a` timeout removed",
    );
}

#[test]
fn a_changed_or_removed_version_pin_is_a_loosening() {
    let changed = Some((
        "true",
        "land",
        "step_a_timeout = \"60\"\nstep_a_version = \"tool 2\"\n",
    ));
    loosens(
        "extra-pin-changed",
        STEP,
        changed,
        "extra step `a` version pin changed (tool 1 → tool 2)",
    );
    let none = Some(("true", "land", "step_a_timeout = \"60\"\n"));
    loosens(
        "extra-pin-removed",
        STEP,
        none,
        "extra step `a` version pin removed",
    );
}

/// Ужесточение свободно: новый шаг, ярус выше, предел меньше, новая версия.
#[test]
fn tightening_a_step_needs_no_trailer() {
    tightens("extra-added", None, STEP);
    let higher = Some((
        "true",
        "commit",
        "step_a_timeout = \"60\"\nstep_a_version = \"tool 1\"\n",
    ));
    tightens("extra-higher", STEP, higher);
    let shorter = Some((
        "true",
        "land",
        "step_a_timeout = \"30\"\nstep_a_version = \"tool 1\"\n",
    ));
    tightens("extra-shorter", STEP, shorter);
    let loose = Some(("true", "land", ""));
    let pinned = Some((
        "true",
        "land",
        "step_a_timeout = \"60\"\nstep_a_version = \"tool 1\"\n",
    ));
    tightens("extra-pinned", loose, pinned);
}
