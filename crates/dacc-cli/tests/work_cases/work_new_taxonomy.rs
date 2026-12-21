//! `work new --taxon` принимает подсистемы таксономии проекта (работа
//! w-work-new-taxonomy): генератор годится любому проекту на DACC, а не только
//! самому DACC. Неизвестный таксон — отказ со списком допустимых значений.

use crate::common;
use crate::work_support;

use common::{Run, TempRepo};
use work_support::planned_repo;

/// Репозиторий с чужой таксономией: подсистемы `Billing` и `Ledger`.
fn foreign_repo(name: &str) -> TempRepo {
    let repo = planned_repo(name);
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Billing, Ledger],\n}\n",
    );
    repo
}

fn work_new(repo: &TempRepo, id: &str, taxon: &str) -> Run {
    repo.tool(&[
        "work",
        "new",
        id,
        "--slice",
        "s-001",
        "--title",
        "Работа",
        "--outcome",
        "Исход",
        "--taxon",
        taxon,
        "--radius",
        "local",
        "--origin",
        "specification",
        "--rfc",
        "rfc-001",
    ])
}

/// Таксон из таксономии проекта принимается и пишется с регистром таксономии.
#[test]
fn work_new_accepts_a_taxon_of_the_project_taxonomy() {
    let repo = foreign_repo("work-new-taxonomy-accept");
    let run = work_new(&repo, "w-bill", "billing");
    assert_eq!(run.code, 0, "{}", run.output());
    let record = std::fs::read_to_string(repo.path("doc/work/w-bill.rs")).unwrap();
    assert!(
        record.contains("taxon: taxon!(Subsystem, Billing),"),
        "{record}"
    );
}

/// Подсистема самого DACC в чужой таксономии — отказ; сообщение перечисляет
/// допустимые значения проекта.
#[test]
fn work_new_refuses_an_unknown_taxon_and_lists_the_allowed_ones() {
    let repo = foreign_repo("work-new-taxonomy-refuse");
    let run = work_new(&repo, "w-bad", "cli");
    assert_ne!(run.code, 0, "{}", run.output());
    let output = run.output();
    assert!(
        output.contains("Billing") && output.contains("Ledger"),
        "{output}"
    );
    assert!(!output.contains("Methodology"), "{output}");
    assert!(!repo.path("doc/work/w-bad.rs").exists());
}
