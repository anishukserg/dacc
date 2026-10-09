//! Происхождение Defect (работа w-defect-origin, решение 63): починка дефекта
//! не требует отдельной записи limitation!, но приземляется с тем же
//! доказательством RedBefore, что и Divergence.

mod common;
mod work_support;

use work_support::*;

/// Работа-дефект без записи ограничения: спецификация и текст нарушенного.
const DEFECT_WORK: &str = "dacc_work::work!(\"w-003\",\n    title: NonEmptyStr::new(\"Починка дефекта\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_001, violated: NonEmptyStr::new(\"значение должно быть починено\") },\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Local,\n    outcome: NonEmptyStr::new(\"Исход починки.\"),\n);\n";

/// Дефект без limitation! приземляется только с доказательством RedBefore —
/// названным или найденным (решение 63): без флага приземление само находит
/// тест коммита, красный на родителе, и записывает его в событие.
#[test]
fn a_defect_work_lands_only_with_a_red_before_proof() {
    let repo = planned_repo("defect-origin-land");
    repo.write("doc/work/w-003.rs", DEFECT_WORK);
    minimal_crate(&repo);
    repo.commit_work("[CHORE](cli): база с крейтом", "w-001");
    fix_commit(
        &repo,
        "[FIX](cli): дефект починен",
        "#[test]\nfn defect_was_red() {\n    assert!(probe::fixed());\n}\n",
    );

    assert_ok(&repo.tool(&["work", "land", "w-003"]));
    let journal = repo.git(&["show", "HEAD:doc/journal.toml"]);
    assert!(journal.contains("red_before = "), "{journal}");
    assert!(journal.contains("defect_was_red"), "{journal}");
}

/// Без теста, красного на родителе, дефект не приземляется: отказ
/// `red-before-none-found`, а не молчаливая посадка.
#[test]
fn a_defect_without_a_red_test_is_refused() {
    let repo = planned_repo("defect-origin-no-red");
    repo.write("doc/work/w-003.rs", DEFECT_WORK);
    minimal_crate(&repo);
    repo.commit_work("[CHORE](cli): база с крейтом", "w-001");
    fix_commit(
        &repo,
        "[FIX](cli): дефект без красного теста",
        "#[test]\nfn always_green() {\n    assert!(true);\n}\n",
    );

    let refused = repo.tool(&["work", "land", "w-003"]);
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(
        refused.verdict().contains("red-before-none-found"),
        "{}",
        refused.output()
    );
}

/// Генератор `work new --origin defect` пишет запись с Defect и нарушенным
/// обещанием; без `--violated` — отказ использования.
#[test]
fn work_new_generates_a_defect_record() {
    let repo = planned_repo("defect-origin-new");
    let run = repo.tool(&[
        "work",
        "new",
        "w-fix-defect",
        "--slice",
        "s-001",
        "--title",
        "Починка",
        "--outcome",
        "Исход",
        "--taxon",
        "cli",
        "--radius",
        "local",
        "--origin",
        "defect",
        "--rfc",
        "rfc-001",
        "--violated",
        "обещание нарушено",
    ]);
    assert_eq!(run.code, 0, "{}", run.output());
    let record = std::fs::read_to_string(repo.path("doc/work/w-fix-defect.rs")).unwrap();
    assert!(
        record.contains("origin: WorkOrigin::Defect { specification: crate::rfc::rfc_001, violated: NonEmptyStr::new(\"обещание нарушено\") },"),
        "{record}"
    );

    let missing = repo.tool(&[
        "work",
        "new",
        "w-fix-other",
        "--slice",
        "s-001",
        "--title",
        "П",
        "--outcome",
        "И",
        "--taxon",
        "cli",
        "--radius",
        "local",
        "--origin",
        "defect",
        "--rfc",
        "rfc-001",
    ]);
    assert_ne!(missing.code, 0, "{}", missing.output());
    assert!(
        missing.output().contains("--violated"),
        "{}",
        missing.output()
    );
}
