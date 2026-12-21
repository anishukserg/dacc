//! Сценарии грязного журнала и атомарной записи (работа w-journal-atomic-write,
//! ADR-2026-057): незакоммиченные события в рабочем дереве — след прерванного
//! запуска; команды работы отказывают на них кодом journal-dirty, а запись
//! журнала идёт через временный файл и переименование.
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;

use common::TempRepo;
use std::fs;

const JOURNAL: &str = "doc/journal.toml";

/// Закоммиченный журнал: одно событие, чтобы он сворачивался.
const BASE: &str =
    "[[events]]\nevent = \"started\"\nwork = \"w-base\"\nat = \"2026-10-09T09:00:00Z\"\n";

/// Событие started, дописанное прерванным запуском.
const PHANTOM: &str =
    "[[events]]\nevent = \"started\"\nwork = \"w-001\"\nat = \"2026-10-09T10:00:00Z\"\n";

/// Журнал рабочего дерева после прерванного запуска: база и фантом.
fn dirty() -> String {
    format!("{BASE}{PHANTOM}")
}

/// Репозиторий с таксономией, срезом, двумя работами и закоммиченным журналом.
fn planned_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli, Work],\n}\n",
    );
    repo.write(
        "doc/slice/s-001.rs",
        "dacc_work::slice!(1,\n    title: NonEmptyStr::new(\"Первый срез\"),\n    specification: crate::rfc::rfc_001,\n);\n",
    );
    for (id, title) in [("w-001", "Первая работа"), ("w-002", "Вторая работа")]
    {
        repo.write(
            &format!("doc/work/{id}.rs"),
            &format!(
                "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"{title}\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n"
            ),
        );
    }
    repo.write("doc/journal/README.md", "журнал\n");
    repo.write(JOURNAL, BASE);
    repo.write(
        "doc/admission/a-agent.rs",
        "dacc_work::admission!(\"a-agent\",\n    identity: Identity::Agent { name: NonEmptyStr::new(\"тест\"), model: NonEmptyStr::new(\"модель\") },\n    rights: Rights { authorship: true, landing: true, irreversible: true },\n);\n",
    );
    repo.set_executor("a-agent");
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): база",
        "-m",
        "Dacc-Work: w-001",
    ]);
    repo
}

/// Имена файлов каталога `doc` с временным суффиксом записи журнала.
fn leftovers(repo: &TempRepo) -> Vec<String> {
    fs::read_dir(repo.path("doc"))
        .expect("каталог doc")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains(".tmp."))
        .collect()
}

/// Прерванный запуск оставил started в рабочем дереве: допуск отказывает
/// кодом journal-dirty, называет файл и способ восстановления и не трогает ни
/// файл, ни историю.
#[test]
fn next_refuses_an_uncommitted_journal_and_says_how_to_recover() {
    let repo = planned_repo("dirty-next");
    repo.write(JOURNAL, &dirty());
    let head = repo.git(&["rev-parse", "HEAD"]);

    let run = repo.tool(&["work", "next"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("journal-dirty"), "{}", run.output());
    assert!(run.stdout.contains(JOURNAL), "{}", run.output());
    assert!(
        run.stdout.contains("git checkout -- doc/journal.toml"),
        "{}",
        run.output()
    );
    assert_eq!(fs::read_to_string(repo.path(JOURNAL)).unwrap(), dirty());
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
}

/// Приземление отказывает так же: грязный журнал не принимается за правду.
#[test]
fn land_refuses_an_uncommitted_journal() {
    let repo = planned_repo("dirty-land");
    repo.write(JOURNAL, &dirty());

    let run = repo.tool(&["work", "land", "w-001"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("journal-dirty"), "{}", run.output());
}

/// Журнал, ещё не попавший в HEAD, тоже грязный.
#[test]
fn a_journal_missing_from_head_is_dirty() {
    let repo = planned_repo("dirty-untracked");
    repo.git(&["rm", "-q", "--cached", JOURNAL]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): без журнала",
        "-m",
        "Dacc-Work: w-001",
    ]);
    repo.write(JOURNAL, &dirty());

    let run = repo.tool(&["work", "next"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("journal-dirty"), "{}", run.output());
}

/// Читающая команда работает на грязном журнале, но предупреждает в stderr:
/// stdout остаётся пригодным для машинного разбора.
#[test]
fn state_warns_about_a_dirty_journal_but_still_answers() {
    let repo = planned_repo("dirty-state");
    repo.write(JOURNAL, &dirty());

    let run = repo.tool(&["work", "state", "w-001"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.stderr.contains("journal-dirty"), "{}", run.output());
    assert!(run.stderr.contains(JOURNAL), "{}", run.output());
    assert!(!run.stdout.contains("journal-dirty"), "{}", run.output());
}

/// После восстановления (`git checkout`) допуск снова работает, а запись не
/// оставляет временных файлов.
#[test]
fn recovery_by_checkout_lets_next_proceed_without_temp_files() {
    let repo = planned_repo("dirty-recover");
    repo.write(JOURNAL, &dirty());
    assert_eq!(repo.tool(&["work", "next"]).code, 1);

    repo.git(&["checkout", "--", JOURNAL]);
    let run = repo.tool(&["work", "next"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(repo.git(&["status", "--porcelain"]).trim().is_empty());
    assert!(leftovers(&repo).is_empty(), "{:?}", leftovers(&repo));
}

/// Сорванный коммит откатывает журнал и не оставляет временных файлов:
/// рабочее дерево после отказа чисто, и следующий запуск не видит грязи.
#[test]
fn a_failed_commit_rolls_back_without_temp_files() {
    let repo = planned_repo("dirty-rollback");
    repo.executable("hooks/pre-commit", "#!/bin/sh\nexit 1\n");

    let run = repo.tool(&["work", "next"]);
    assert_ne!(run.code, 0, "{}", run.output());
    assert_eq!(fs::read_to_string(repo.path(JOURNAL)).unwrap(), BASE);
    assert!(leftovers(&repo).is_empty(), "{:?}", leftovers(&repo));
    assert!(!run.output().contains("journal-dirty"), "{}", run.output());
}
