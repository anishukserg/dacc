//! Порождённые пути проекта как ручка ослабления (ADR-2026-061 и 066, работа
//! w-review-binds-tree): путь в `derived_paths` прощает приземлению различие в
//! нём, поэтому новый путь ослабляет и требует трейлер `Dacc-Loosen`, а снятие
//! пути ужесточает.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;
use crate::loosening_base::started;

use common::{Run, TempRepo};

fn toml(paths: &[&str]) -> String {
    let floor = "doctest_floor = \"47\"\n";
    if paths.is_empty() {
        floor.to_owned()
    } else {
        format!("{floor}derived_paths = \"{}\"\n", paths.join(" "))
    }
}

/// Репозиторий с базовым коммитом, где объявлены пути `paths`.
fn base(name: &str, paths: &[&str]) -> TempRepo {
    started(name, &[("dacc.toml", &toml(paths))])
}

/// Коммит `dacc.toml` с путями `to` поверх базы с путями `from`.
fn change(name: &str, from: &[&str], to: &[&str], trailer: Option<&str>) -> Run {
    let repo = base(name, from);
    repo.write("dacc.toml", &toml(to));
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    let file = repo.outside(
        "message.txt",
        &format!("[FEAT](cli): порождённые пути\n\nDacc-Work: w-dec\n{extra}"),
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

fn loosens(name: &str, from: &[&str], to: &[&str], knob: &str) {
    let run = change(&format!("{name}-bare"), from, to, None);
    assert_eq!(run.code, 4, "{}", run.output());
    let out = run.output();
    assert!(out.contains("loosening-unstated"), "{out}");
    assert!(out.contains(knob), "{out}");
    let run = change(
        &format!("{name}-stated"),
        from,
        to,
        Some("Dacc-Loosen: сайт порождается командой проекта"),
    );
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Первое объявление ключа и добавление пути прощают различие там, где его не
/// прощали: ослабление.
#[test]
fn a_new_derived_path_is_a_loosening() {
    loosens(
        "derived-first",
        &[],
        &["site/src"],
        "derived_paths widened: site/src",
    );
    loosens(
        "derived-second",
        &["site/src"],
        &["site/src", "gen"],
        "derived_paths widened: gen",
    );
}

/// Снятие пути возвращает различию вес: ужесточение, трейлер не нужен.
#[test]
fn dropping_a_derived_path_is_a_tightening() {
    let run = change("derived-drop", &["site/src", "gen"], &["site/src"], None);
    assert_eq!(run.code, 0, "{}", run.output());
}
