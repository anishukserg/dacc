//! Входящие (решение 65, работа w-intake-record): каталог `intake` порождает
//! `IntakeRef`, модуль ссылок, список и утверждение сверки заявок с работами.
//! Каталог необязателен; конструктор скана в записи — обход.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 5 мест на 2026-12-15")]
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

/// Запись `intake!` с заданным исходом.
fn record(id: &str, outcome: &str) -> String {
    format!(
        "dacc_work::intake!(\"{id}\",\n    title: NonEmptyStr::new(\"Нужен экспорт\"),\n    \
         kind: IntakeKind::Request,\n    source: NonEmptyStr::new(\"пилот\"),\n    \
         owner: crate::admission::a_maintainer,\n    opened: date!(2026, 10, 1),\n    \
         due: date!(2026, 10, 15),\n    outcome: {outcome},\n);\n"
    )
}

/// Каталог реестра с пустыми каталогами записей; `intake` — по запросу.
fn fixture(tag: &str, intakes: Option<&[(&str, String)]>) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-scan-intake")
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
    fs::write(root.join("adr/adr-direct-plan.rs"), ACTIVE).expect("запись создана");
    if let Some(files) = intakes {
        fs::create_dir_all(root.join("intake")).expect("каталог создан");
        for (name, text) in files {
            fs::write(root.join("intake").join(name), text).expect("запись записана");
        }
    }
    root
}

fn emit(root: &Path) -> Result<String, dacc_scan::ScanError> {
    dacc_scan::emit_registry(root, &[], &root.join("out"))?;
    let plan = root.join("out/plan.rs");
    fs::read_to_string(&plan)
        .map_err(|error| dacc_scan::ScanError::Io(format!("{}: {error}", plan.display())))
}

/// Запись во входящих порождает ссылку, список и сверку заявок с работами.
#[test]
fn an_intake_record_generates_its_ref_list_and_reconciliation() {
    let root = fixture(
        "generated",
        Some(&[("i-export.rs", record("i-export", "IntakeOutcome::Open"))]),
    );
    let plan = emit(&root).expect("реестр со входящими собран");
    assert!(plan.contains("pub mod intake {"), "{plan}");
    assert!(
        plan.contains("pub const i_export: IntakeRef = IntakeRef::__from_scan(\"i-export\");"),
        "{plan}"
    );
    assert!(
        plan.contains("pub static ALL_INTAKES: &[&dacc_work::Intake]"),
        "{plan}"
    );
    assert!(
        plan.contains("dacc_work::intakes_reconciled(ALL_INTAKES, ALL_WORK)"),
        "{plan}"
    );
}

/// Каталога нет вовсе — реестр валиден: модуль и список пусты, а сверку скан
/// не порождает (сверять нечего).
#[test]
fn a_registry_without_an_intake_directory_stays_valid() {
    let root = fixture("nodir", None);
    let plan = emit(&root).expect("реестр без входящих собран");
    assert!(plan.contains("pub mod intake {"), "{plan}");
    assert!(!plan.contains("i_export"), "{plan}");
    assert!(!plan.contains("intakes_reconciled"), "{plan}");
}

/// Запись входящего — чистые данные: конструктор скана в ней — обход, как и в
/// любой записи реестра.
#[test]
fn an_intake_record_cannot_forge_a_reference() {
    let forged = record(
        "i-export",
        "IntakeOutcome::BecameWork(WorkRef::__from_scan(\"w-export\"))",
    );
    let root = fixture("forged", Some(&[("i-export.rs", forged)]));
    let error = emit(&root).expect_err("подделка принята").to_string();
    assert!(error.contains("i-export.rs"), "{error}");
    assert!(error.contains("__from_scan"), "{error}");
}

/// Идентификатор записи входящего совпадает с именем файла.
#[test]
fn an_intake_record_id_must_match_its_file_name() {
    let root = fixture(
        "mismatch",
        Some(&[("i-export.rs", record("i-other", "IntakeOutcome::Open"))]),
    );
    let error = emit(&root).expect_err("расхождение принято").to_string();
    assert!(error.contains("i-export"), "{error}");
}

/// Файл другого вида в каталоге (текст предложения) записью не считается.
#[test]
fn a_proposal_text_file_is_not_a_record() {
    let root = fixture(
        "text",
        Some(&[
            ("i-export.rs", record("i-export", "IntakeOutcome::Open")),
            ("i-export.md", "# Предложение\n".to_owned()),
        ]),
    );
    emit(&root).expect("текст предложения не мешает скану");
}
