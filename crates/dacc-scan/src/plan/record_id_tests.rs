//! Тесты сверки идентификатора записи с именем файла.

use super::record_id::check_record_id;
use crate::ScanError;

const RECORD: &str = "dacc_work::work!(\"w-a\", title: NonEmptyStr::new(\"x\"),);";

#[test]
fn a_matching_literal_passes_and_a_differing_one_is_named() {
    assert!(check_record_id(RECORD, "work", "w-a", "w-a.rs").is_ok());
    let err = check_record_id(RECORD, "work", "w-b", "w-b.rs").unwrap_err();
    assert!(
        matches!(&err, ScanError::IdMismatch { declared, expected, .. }
            if declared == "w-a" && expected == "w-b"),
        "{err}"
    );
}

/// Первый аргумент не литерал — не сверяется молча, а отвергается.
#[test]
fn a_non_literal_first_argument_is_refused() {
    let text = "dacc_work::work!(w_a, title: NonEmptyStr::new(\"x\"),);";
    assert!(matches!(
        check_record_id(text, "work", "w-a", "w-a.rs"),
        Err(ScanError::Parse { .. })
    ));
}

/// Сквозной сценарий: `doc/work/w-a.rs` с литералом `w-b` не собирается.
#[test]
fn a_record_whose_id_differs_from_its_file_name_is_refused() {
    let root = std::env::temp_dir().join(format!("dacc-idmismatch-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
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
    ] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    let adr = "dacc_knowledge::adr!(status: DocStatus::Active,);";
    std::fs::write(root.join("adr/adr-direct-plan.rs"), adr).unwrap();
    let work = "dacc_work::work!(\"w-b\", title: NonEmptyStr::new(\"x\"),);";
    std::fs::write(root.join("work/w-a.rs"), work).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();

    let err = crate::emit_registry(&root, &[], &out).expect_err("w-a.rs с id w-b принят");
    match &err {
        ScanError::IdMismatch {
            file,
            declared,
            expected,
        } => {
            assert!(file.ends_with("w-a.rs"), "{err}");
            assert_eq!((declared.as_str(), expected.as_str()), ("w-b", "w-a"));
        }
        other => panic!("ожидалась IdMismatch, получено: {other}"),
    }
    assert!(err.to_string().contains("fix:"), "{err}");
}
