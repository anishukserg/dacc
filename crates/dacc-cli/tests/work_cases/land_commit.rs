//! Приземление более раннего коммита работы (работа w-land-older-commit):
//! `work land --commit <ревизия>` приземляет коммит работы и тогда, когда после
//! него журнал уже дописан приземлением другой работы. Дописывание журнала
//! сверяется с родителем приземляемого коммита, а не с HEAD.

use crate::work_support::two_defects_repo;

const LIB_AFTER: &str =
    "//! Probe crate for the full gate.\n\n/// Значение.\npub fn value() -> u32 {\n    2\n}\n";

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
