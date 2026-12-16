//! Связи проверок (решение 66, работа w-review-links): каждая запись `review!`
//! порождает строку таблицы `REVIEW_LINKS` — работа, проверяющий и признак
//! открытых находок, — из которой приземление берёт проверку работы. Запись —
//! чистые данные: конструктор скана в ней — обход, как везде в реестре.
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

/// Запись `review!` с заданной ссылкой на работу.
fn record(id: &str, work: &str) -> String {
    format!(
        "dacc_knowledge::review!(\"{id}\",\n    title: NonEmptyStr::new(\"Проверка\"),\n    \
         angle: NonEmptyStr::new(\"угол\"),\n    work: {work},\n    \
         reviewer: Reviewer::Profile(crate::admission::a_maintainer),\n    \
         reviewed: Reviewed::Unbound,\n    findings: &[],\n    \
         authors: nonempty_str![\"Рецензент\"],\n    decided_at: date!(2026, 10, 12),\n);\n"
    )
}

fn fixture(tag: &str, reviews: &[(&str, String)]) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-scan-review")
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
    for (name, text) in reviews {
        fs::write(root.join("review").join(name), text).expect("запись записана");
    }
    root
}

fn emit(root: &Path) -> Result<String, dacc_scan::ScanError> {
    dacc_scan::emit_registry(root, &[], &root.join("out"))?;
    let plan = root.join("out/plan.rs");
    fs::read_to_string(&plan)
        .map_err(|error| dacc_scan::ScanError::Io(format!("{}: {error}", plan.display())))
}

/// Запись проверки порождает ссылку, список и таблицу связей, по строке на запись.
#[test]
fn a_review_record_generates_its_link_row() {
    let root = fixture(
        "generated",
        &[("v-one.rs", record("v-one", "crate::work::w_one"))],
    );
    let plan = emit(&root).expect("реестр с проверкой собран");
    assert!(
        plan.contains("pub const v_one: ReviewRef = ReviewRef::__from_scan(\"v-one\");"),
        "{plan}"
    );
    assert!(
        plan.contains("pub static REVIEW_LINKS: &[dacc_knowledge::ReviewLink] = &["),
        "{plan}"
    );
    assert!(
        plan.contains("dacc_knowledge::ReviewLink::of(&v_one::REVIEW),"),
        "{plan}"
    );
}

/// Реестр без проверок валиден: таблица связей есть и пуста.
#[test]
fn a_registry_without_reviews_has_an_empty_link_table() {
    let root = fixture("empty", &[]);
    let plan = emit(&root).expect("реестр без проверок собран");
    assert!(
        plan.contains("pub static REVIEW_LINKS: &[dacc_knowledge::ReviewLink] = &["),
        "{plan}"
    );
    assert!(!plan.contains("ReviewLink::of"), "{plan}");
}

/// Подделка ссылки на работу конструктором скана — обход.
#[test]
fn a_review_cannot_forge_its_work_reference() {
    let forged = record("v-one", "WorkRef::__from_scan(\"w-one\")");
    let root = fixture("forged", &[("v-one.rs", forged)]);
    let error = emit(&root).expect_err("подделка принята").to_string();
    assert!(error.contains("v-one.rs"), "{error}");
    assert!(error.contains("__from_scan"), "{error}");
}
