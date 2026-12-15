//! Происхождение Request (работа w-intake-record, решение 65): работа,
//! выросшая из входящей заявки, создаётся `work new --origin request --intake`
//! и приземляется с обычным доказательством — это не дефект.
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;
mod work_support;

use work_support::*;

/// Работа из заявки; тест коммита зелёный и до, и после — для дефекта этого
/// мало, для Request достаточно.
const REQUEST_WORK: &str = "dacc_work::work!(\"w-003\",\n    title: NonEmptyStr::new(\"Работа из заявки\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Request(crate::intake::i_ask),\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Local,\n    outcome: NonEmptyStr::new(\"Исход работы.\"),\n);\n";

/// Заявка, из которой выросла работа: исход «стала работой».
const INTAKE: &str = "dacc_work::intake!(\"i-ask\",\n    title: NonEmptyStr::new(\"Нужен экспорт\"),\n    kind: IntakeKind::Request,\n    source: NonEmptyStr::new(\"пилот\"),\n    owner: crate::admission::a_maintainer,\n    opened: date!(2026, 10, 1),\n    due: date!(2026, 10, 15),\n    outcome: IntakeOutcome::BecameWork(crate::work::w_003),\n);\n";

/// Request приземляется без RedBefore: тест коммита зелёный на родителе, а
/// дефект на том же коммите был бы отказан кодом `red-before-none-found`.
#[test]
fn a_request_work_lands_with_an_ordinary_proof() {
    let repo = planned_repo("request-origin-land");
    repo.write("doc/work/w-003.rs", REQUEST_WORK);
    repo.write("doc/intake/i-ask.rs", INTAKE);
    minimal_crate(&repo);
    repo.commit_work("[CHORE](cli): база с крейтом", "w-001");
    fix_commit(
        &repo,
        "[FEAT](cli): работа из заявки",
        "#[test]\nfn always_green() {\n    assert!(std::env::args().count() > 0);\n}\n",
    );

    assert_ok(&repo.tool(&["work", "land", "w-003"]));
    let journal = repo.git(&["show", "HEAD:doc/journal.toml"]);
    assert!(!journal.contains("red_before = "), "{journal}");
}

/// Генератор `work new --origin request --intake` пишет запись с Request;
/// без `--intake` — отказ использования, который называет недостающее.
#[test]
fn work_new_generates_a_request_record() {
    let repo = planned_repo("request-origin-new");
    let args = |slug: &'static str, tail: &[&'static str]| -> Vec<&'static str> {
        let mut words = vec![
            "work",
            "new",
            slug,
            "--slice",
            "s-001",
            "--title",
            "Из заявки",
            "--outcome",
            "Исход",
            "--taxon",
            "cli",
            "--radius",
            "local",
            "--origin",
            "request",
        ];
        words.extend_from_slice(tail);
        words
    };
    let run = repo.tool(&args("w-from-ask", &["--intake", "i-ask"]));
    assert_eq!(run.code, 0, "{}", run.output());
    let record = std::fs::read_to_string(repo.path("doc/work/w-from-ask.rs")).unwrap();
    assert!(
        record.contains("origin: WorkOrigin::Request(crate::intake::i_ask),"),
        "{record}"
    );

    let missing = repo.tool(&args("w-from-nothing", &[]));
    assert_ne!(missing.code, 0, "{}", missing.output());
    assert!(
        missing.output().contains("--intake"),
        "{}",
        missing.output()
    );
}
