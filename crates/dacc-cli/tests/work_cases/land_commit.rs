//! Приземление более раннего коммита работы (работа w-land-older-commit):
//! `work land --commit <ревизия>` приземляет коммит работы и тогда, когда после
//! него журнал уже дописан приземлением другой работы. Дописывание журнала
//! сверяется с родителем приземляемого коммита, а не с HEAD.

use crate::common;

use common::TempRepo;

const LIB_BEFORE: &str =
    "//! Probe crate for the full gate.\n\n/// Значение.\npub fn value() -> u32 {\n    1\n}\n";

const LIB_AFTER: &str =
    "//! Probe crate for the full gate.\n\n/// Значение.\npub fn value() -> u32 {\n    2\n}\n";

/// Работа-дефект с происхождением Divergence.
fn defect(id: &str) -> String {
    format!(
        "dacc_work::work!(\"{id}\",\n    title: NonEmptyStr::new(\"Починка {id}\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Divergence {{ specification: crate::rfc::rfc_001, limitation: crate::limitation::l_001 }},\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Local,\n    outcome: NonEmptyStr::new(\"Исход.\"),\n);\n"
    )
}

/// Репозиторий с крейтом `probe` и двумя работами-дефектами w-003 и w-004.
fn two_defects_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli, Work],\n}\n",
    );
    repo.write(
        "doc/slice/s-001.rs",
        "dacc_work::slice!(1,\n    title: NonEmptyStr::new(\"Первый срез\"),\n    specification: crate::rfc::rfc_001,\n);\n",
    );
    repo.write(
        "doc/work/w-001.rs",
        "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"Первая работа\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
    );
    repo.write("doc/work/w-003.rs", &defect("w-003"));
    repo.write("doc/work/w-004.rs", &defect("w-004"));
    repo.write(
        "doc/admission/a-maintainer.rs",
        "dacc_work::admission!(\"a-maintainer\",\n    identity: Identity::Human { name: NonEmptyStr::new(\"сопровождающий\") },\n    rights: Rights { authorship: true, landing: true, irreversible: true },\n);\n",
    );
    repo.write("doc/journal/README.md", "журнал\n");
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write("src/lib.rs", LIB_BEFORE);
    repo.commit_work("[CHORE](cli): база", "w-001");
    repo.set_executor("a-maintainer");
    repo
}

#[test]
fn an_earlier_work_commit_lands_after_the_journal_moved_on() {
    let repo = two_defects_repo("land-older-commit");

    repo.write(
        "tests/value.rs",
        "#[test]\nfn value_is_two() {\n    assert_eq!(probe::value(), 2);\n}\n",
    );
    repo.write("src/lib.rs", LIB_AFTER);
    repo.commit_work("[FIX](cli): значение двойка", "w-003");
    let earlier = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();

    repo.write(
        "tests/added.rs",
        "#[test]\nfn api_exists() {\n    assert_eq!(probe::added(), 3);\n}\n",
    );
    repo.write(
        "src/lib.rs",
        &format!("{LIB_AFTER}\n/// Новый API.\npub fn added() -> u32 {{\n    3\n}}\n"),
    );
    repo.commit_work("[FIX](cli): новый API", "w-004");
    let later = repo.tool(&["work", "land", "w-004", "--red-before", "added::api_exists"]);
    assert_eq!(later.code, 0, "{}", later.output());

    let run = repo.tool(&[
        "work",
        "land",
        "w-003",
        "--commit",
        &earlier,
        "--red-before",
        "value::value_is_two",
    ]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
}
