//! Ёмкость долга как ручка ослабления (ADR-2026-061 и 065, работа
//! w-debt-capacity): добавление ключа `debt_capacity` ужесточает (было
//! «без предела»), снижение ужесточает, рост и снятие ключа ослабляют и
//! требуют трейлер `Dacc-Loosen`.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;
use crate::loosening_base::started;

use common::{Run, TempRepo};

fn toml(capacity: Option<usize>) -> String {
    let floor = "doctest_floor = \"47\"\n";
    match capacity {
        Some(n) => format!("{floor}debt_capacity = \"{n}\"\n"),
        None => floor.to_owned(),
    }
}

/// Репозиторий с базовым коммитом, где ёмкость — `capacity`.
fn base(name: &str, capacity: Option<usize>) -> TempRepo {
    started(name, &[("dacc.toml", &toml(capacity))])
}

/// Коммит `dacc.toml` с ёмкостью `to` поверх базы с ёмкостью `from`.
fn change(
    name: &str,
    from: Option<usize>,
    to: Option<usize>,
    trailer: Option<&str>,
) -> (TempRepo, Run) {
    let repo = base(name, from);
    repo.write("dacc.toml", &toml(to));
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    let file = repo.outside(
        "message.txt",
        &format!("[FEAT](cli): ёмкость\n\nDacc-Work: w-dec\n{extra}"),
    );
    let run = repo.tool(&[
        "commit",
        "--no-regen",
        "-F",
        file.to_str().expect("путь в UTF-8"),
        "--",
        "dacc.toml",
    ]);
    (repo, run)
}

fn loosens(name: &str, from: Option<usize>, to: Option<usize>, knob: &str) {
    let (_, run) = change(&format!("{name}-bare"), from, to, None);
    assert_eq!(run.code, 4, "{}", run.output());
    let out = run.output();
    assert!(out.contains("loosening-unstated"), "{out}");
    assert!(out.contains(knob), "{out}");
    let (_, run) = change(
        &format!("{name}-stated"),
        from,
        to,
        Some("Dacc-Loosen: осознанное решение"),
    );
    assert_eq!(run.code, 0, "{}", run.output());
}

fn tightens(name: &str, from: Option<usize>, to: Option<usize>) {
    let (_, run) = change(name, from, to, None);
    assert_eq!(run.code, 0, "{}", run.output());
}

#[test]
fn a_raised_debt_capacity_is_a_loosening() {
    loosens(
        "cap-raise",
        Some(5),
        Some(8),
        "debt_capacity raised (5 → 8)",
    );
}

#[test]
fn a_removed_debt_capacity_is_a_loosening() {
    loosens(
        "cap-remove",
        Some(5),
        None,
        "debt_capacity removed (5 → none)",
    );
}

/// Было «без предела»: любой предел сужает, как и снижение заданного.
#[test]
fn adding_or_lowering_the_debt_capacity_is_a_tightening() {
    tightens("cap-add", None, Some(5));
    tightens("cap-lower", Some(5), Some(3));
}
