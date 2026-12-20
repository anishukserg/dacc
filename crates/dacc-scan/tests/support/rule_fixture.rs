//! Крейт-реестр во временном каталоге и помощники записей `rule!`: общие у файлов `tests/`,
//! которые проверяют скан записей правил.

// Каждый файл тестов пользуется своей частью помощников.
#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 7 мест на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 8 мест на 2026-12-15")]

use std::fs;
use std::path::{Path, PathBuf};

use dacc_scan::rules::scan_rules;

#[path = "snapshot_row.rs"]
mod snapshot_row;

pub const ACTIVE: &str = "dacc_knowledge::adr!(status: DocStatus::Active,);";
pub const WORK: &str = "dacc_work::work!(\"w-split-gate\", title: NonEmptyStr::new(\"x\"),);";

pub const NO_MOD_RS: &str = r#"
dacc_work::rule!("r-no-mod-rs",
    origin: crate::adr::adr_direct_plan,
    measure: dacc_rules::Measure::NoModRs,
    known: &[],
);
"#;

/// Снимок рабочего пространства из имён членов: каждый — `crates/<имя>`, линты от пространства,
/// без build-скрипта, зависимостей и сторонних зависимостей, публикуется (восемь полей, 1.2.0).
pub fn snapshot(names: &[&str]) -> String {
    let mut text = String::from("# порождено cargo dacc emit workspace — не править\n");
    for name in names {
        text += &snapshot_row::row(
            name,
            &format!("crates/{name}"),
            ["workspace", "no", "", "", "yes"],
        );
    }
    text
}

/// Кладёт [`snapshot`] в каталог реестра `root`.
pub fn write_snapshot(root: &Path, names: &[&str]) {
    fs::write(root.join("workspace.tsv"), snapshot(names)).expect("снимок записан");
}

/// Реестр с каталогами записей; `rule/` создаётся, только если есть записи.
pub fn fixture(tag: &str, rules: &[(&str, &str)]) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-scan-rule")
        .join(format!("{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for dir in [
        "adr",
        "rfc",
        "thrust",
        "slice",
        "work",
        "obligation",
        "limitation",
        "upgrade",
        "invariant",
        "review",
        "guarantee",
        "level",
        "admission",
        "journal",
        "out",
    ] {
        fs::create_dir_all(root.join(dir)).expect("каталог создан");
    }
    fs::write(root.join("adr/adr-direct-plan.rs"), ACTIVE).expect("решение записано");
    fs::write(root.join("work/w-split-gate.rs"), WORK).expect("работа записана");
    if !rules.is_empty() {
        fs::create_dir_all(root.join("rule")).expect("каталог правил создан");
    }
    for (name, text) in rules {
        fs::write(root.join("rule").join(name), text).expect("правило записано");
    }
    root
}

pub fn emit(root: &Path) -> Result<String, dacc_scan::ScanError> {
    let out = root.join("out");
    dacc_scan::emit_registry(root, &[], &out)?;
    let plan = out.join("plan.rs");
    fs::read_to_string(&plan)
        .map_err(|error| dacc_scan::ScanError::Io(format!("{}: {error}", plan.display())))
}

/// Отказ называет файл правила и причину — и скан данных, и порождение.
pub fn assert_refused(tag: &str, text: &str, reason: &str) {
    let root = fixture(tag, &[("r-x.rs", text)]);
    let file = root.join("rule/r-x.rs").display().to_string();
    for (what, result) in [
        ("scan_rules", scan_rules(&root).map(|_| String::new())),
        ("emit_registry", emit(&root)),
    ] {
        let err = result.expect_err(&format!("{what}: негодное правило принято"));
        let message = err.to_string();
        assert!(message.contains(&file), "{what}: нет «{file}»: {message}");
        assert!(
            message.contains(reason),
            "{what}: нет «{reason}»: {message}"
        );
    }
}

pub fn rule(measure: &str, known: &str) -> String {
    format!(
        "dacc_work::rule!(\"r-x\", origin: crate::adr::adr_direct_plan, measure: {measure}, known: &[{known}],);"
    )
}

pub fn entry(path: &str, measure: &str, work: &str) -> String {
    format!(
        "dacc_work::Known {{ path: \"{path}\", measure: {measure}, discharge: dacc_work::DebtDischarge::ByWork(crate::work::{work}) }},"
    )
}
