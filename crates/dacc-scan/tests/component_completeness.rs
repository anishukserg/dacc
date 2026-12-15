//! Полнота записей component! (решение 56, работа w-component-record): каждый
//! член снимка `workspace.tsv` принадлежит ровно одной записи. Нарушение — ошибка
//! скана с именем члена, а не находка гейта.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use std::{
    fs,
    path::{Path, PathBuf},
};

const ACTIVE: &str = "dacc_knowledge::adr!(status: DocStatus::Active,);";

/// Снимок из двух членов: `alpha` и `beta-two`.
const SNAPSHOT: &str = "# порождено cargo dacc emit workspace — не править\n\
    alpha\tcrates/alpha\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=\n\
    beta-two\tcrates/beta-two\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=alpha:normal\n";

/// Запись component! для члена; путь члена — через модуль `workspace`.
fn record(id: &str, ident: &str) -> String {
    format!(
        "dacc_work::component!(\"{id}\",\n    member: crate::workspace::{ident},\n    \
         subsystem: taxon!(Subsystem, Scan),\n    owner: taxon!(Team, Core),\n    \
         rules: RulesEntry::Macro,\n);\n"
    )
}

/// Каталог реестра с пустыми каталогами записей (включая `component`), одним
/// решением, снимком и заданными записями компонентов: имя файла → текст.
fn fixture(tag: &str, snapshot: Option<&str>, components: &[(&str, String)]) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-scan-component")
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
        "component",
        "out",
    ] {
        fs::create_dir_all(root.join(dir)).expect("каталог создан");
    }
    fs::write(root.join("adr/adr-direct-plan.rs"), ACTIVE).expect("запись создана");
    if let Some(text) = snapshot {
        fs::write(root.join("workspace.tsv"), text).expect("снимок записан");
    }
    for (name, text) in components {
        fs::write(root.join("component").join(name), text).expect("запись компонента записана");
    }
    root
}

fn emit(root: &Path) -> Result<(), dacc_scan::ScanError> {
    dacc_scan::emit_registry(root, &[], &root.join("out"))
}

/// Обе записи на месте — скан проходит и порождает модуль `component`.
#[test]
fn every_member_with_a_component_record_passes() {
    let root = fixture(
        "complete",
        Some(SNAPSHOT),
        &[
            ("c-alpha.rs", record("c-alpha", "alpha")),
            ("c-beta-two.rs", record("c-beta-two", "beta_two")),
        ],
    );
    emit(&root).expect("полный набор записей принят");
    let plan = fs::read_to_string(root.join("out/plan.rs")).expect("plan.rs записан");
    assert!(plan.contains("ALL_COMPONENTS"), "{plan}");
    assert!(plan.contains("pub mod component {"), "{plan}");
    assert!(
        plan.contains("ComponentRef::__from_scan(\"c-beta-two\")"),
        "{plan}"
    );
}

/// У члена нет записи — ошибка называет члена.
#[test]
fn a_member_without_a_component_record_is_refused() {
    let root = fixture(
        "missing",
        Some(SNAPSHOT),
        &[("c-alpha.rs", record("c-alpha", "alpha"))],
    );
    let error = emit(&root).expect_err("член без записи принят").to_string();
    assert!(
        error.contains("member beta-two has no component! record"),
        "{error}"
    );
    assert!(!error.contains("member alpha has"), "{error}");
}

/// Каталога записей нет вовсе — не хуже пустого каталога: все члены без записей.
#[test]
fn a_missing_component_directory_leaves_every_member_uncovered() {
    let root = fixture("nodir", Some(SNAPSHOT), &[]);
    fs::remove_dir_all(root.join("component")).expect("каталог удалён");
    let error = emit(&root)
        .expect_err("члены без записей приняты")
        .to_string();
    assert!(
        error.contains("member alpha has no component! record"),
        "{error}"
    );
}

/// Две записи на одного члена — ошибка, а не молчаливый выбор одной из них.
#[test]
fn two_component_records_for_one_member_are_refused() {
    let root = fixture(
        "duplicate",
        Some(SNAPSHOT),
        &[
            ("c-alpha.rs", record("c-alpha", "alpha")),
            ("c-alpha-again.rs", record("c-alpha-again", "alpha")),
            ("c-beta-two.rs", record("c-beta-two", "beta_two")),
        ],
    );
    let error = emit(&root)
        .expect_err("две записи на члена приняты")
        .to_string();
    assert!(
        error.contains("member alpha has more than one component! record"),
        "{error}"
    );
    assert!(error.contains("c-alpha"), "{error}");
}

/// Запись без поля member не может доказать покрытие.
#[test]
fn a_component_record_without_a_member_field_is_refused() {
    let bare = "dacc_work::component!(\"c-alpha\", owner: taxon!(Team, Core),);\n".to_owned();
    let root = fixture("nomember", Some(SNAPSHOT), &[("c-alpha.rs", bare)]);
    let error = emit(&root)
        .expect_err("запись без member принята")
        .to_string();
    assert!(error.contains("no `member:` field"), "{error}");
}

/// Снимка нет — полноту не с чем сверять: записи не требуются.
#[test]
fn without_a_snapshot_there_is_no_completeness_check() {
    let root = fixture("nosnapshot", None, &[]);
    emit(&root).expect("без снимка полнота не проверяется");
}
