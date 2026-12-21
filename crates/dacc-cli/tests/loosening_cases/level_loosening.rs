//! Понижение объявленного уровня — ручка ослабления (ADR-2026-061 и 065,
//! работа w-level-executor): коммит, снижающий `level:` записи `level!` или
//! удаляющий запись, несёт трейлер `Dacc-Loosen`. Повышение свободно: его
//! проверяет калитка, требуя выполненных требований.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;
use crate::loosening_base::{started, FLOOR};

use common::{Run, TempRepo};

const TAXONOMY: &str = "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli, Work],\n}\n";

fn record(subsystem: &str, level: &str) -> String {
    format!(
        "dacc_work::level!(\"level-{}\",\n    subsystem: taxon!(Subsystem, {subsystem}),\n    level: Level::{level},\n);\n",
        subsystem.to_lowercase()
    )
}

/// Репозиторий с базовым коммитом, где у Cli записан уровень `level`.
fn base(name: &str, level: &str) -> TempRepo {
    started(
        name,
        &[
            ("doc/taxonomy.rs", TAXONOMY),
            ("dacc.toml", FLOOR),
            ("doc/level/level-cli.rs", &record("Cli", level)),
        ],
    )
}

/// Коммит правки `edit` поверх базы с уровнем `from`.
fn change(
    name: &str,
    from: &str,
    edit: impl Fn(&TempRepo),
    trailer: Option<&str>,
    path: &str,
) -> Run {
    let repo = base(name, from);
    edit(&repo);
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    let file = repo.outside(
        "message.txt",
        &format!("[FEAT](cli): уровень\n\nDacc-Work: w-dec\n{extra}"),
    );
    repo.tool(&[
        "commit",
        "--no-regen",
        "-F",
        file.to_str().expect("путь в UTF-8"),
        "--",
        path,
    ])
}

const PATH: &str = "doc/level/level-cli.rs";

fn lower_to(level: &'static str) -> impl Fn(&TempRepo) {
    move |repo| repo.write(PATH, &record("Cli", level))
}

fn loosens(name: &str, from: &str, edit: impl Fn(&TempRepo), path: &str, knob: &str) {
    let run = change(&format!("{name}-bare"), from, &edit, None, path);
    assert_eq!(run.code, 4, "{}", run.output());
    let out = run.output();
    assert!(out.contains("loosening-unstated"), "{out}");
    assert!(out.contains(knob), "{out}");
    let run = change(
        &format!("{name}-stated"),
        from,
        &edit,
        Some("Dacc-Loosen: осознанное решение"),
        path,
    );
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Красный до работы: понижение L3 → L2 проходило без трейлера.
#[test]
fn lowering_a_level_is_a_loosening() {
    loosens(
        "level-lower",
        "L3",
        lower_to("L2"),
        PATH,
        "level cli: lowered (L3 → L2)",
    );
}

/// Удалённая запись уровня — понижение до «не объявлено», не обход.
#[test]
fn removing_a_level_record_is_a_loosening() {
    loosens(
        "level-remove",
        "L2",
        |repo| {
            repo.git(&["rm", "-q", "-f", PATH]);
        },
        PATH,
        "level cli: lowered (L2 → none)",
    );
}

/// Повышение и новая запись ничего не ослабляют.
#[test]
fn raising_and_adding_a_level_record_are_free() {
    let raise = change("level-raise", "L1", lower_to("L2"), None, PATH);
    assert_eq!(raise.code, 0, "{}", raise.output());
    let added = change(
        "level-add",
        "L1",
        |repo| repo.write("doc/level/level-work.rs", &record("Work", "L1")),
        None,
        "doc/level/level-work.rs",
    );
    assert_eq!(added.code, 0, "{}", added.output());
}
