//! Доказательство RedBefore при приземлении коммитом одного журнала (ADR-2026-079,
//! работа w-review-binding-durable). Правило «проверка называет коммит истории»
//! оставляет приземляемому коммиту журнал: тесты и правка уже лежат в коммите
//! содержимого. Красный прогон берётся с ближайшего предка приземляемого коммита
//! (из его родителя), который несёт трейлер `Dacc-Work: <эта работа>` и добавляет
//! или меняет тестовые файлы: на родителе ЭТОГО коммита, с его тестовыми файлами.
//! Доказательство то же — тест падает без правки, — меняется только коммит, на
//! котором оно снимается. Нет такого предка — прежний отказ `red-before-none-found`
//! с названным правилом; тест на родителе зелёный (правка и тест в разных коммитах,
//! тест позже правки) — отказ, как и прежде.
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;
use crate::done_support;
use crate::independence_support;
use crate::work_support;

use common::{Run, TempRepo};
use done_support::*;
use independence_support::*;

/// Работа-дефект w-050 радиуса Crate: приземление требует независимой проверки и
/// RedBefore.
fn defect(id: &str) -> String {
    format!(
        "dacc_work::work!(\"{id}\",\n    title: NonEmptyStr::new(\"Починка {id}\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Defect {{ specification: crate::rfc::rfc_001, violated: NonEmptyStr::new(\"значение должно быть починено\") }},\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Crate,\n    outcome: NonEmptyStr::new(\"Исход починки.\"),\n);\n"
    )
}

fn repo(name: &str) -> TempRepo {
    let repo = indep_repo(name, &[]);
    repo.write("doc/work/w-050.rs", &defect("w-050"));
    fold_into_root(&repo);
    repo
}

/// Коммит содержимого: правка и красный на родителе тест вместе, с трейлером `work`.
fn content_commit(repo: &TempRepo, work: &str) -> String {
    fix(repo);
    repo.commit_work("[FIX](cli): починка", work);
    head(repo)
}

/// `work done` без путей под a-anna, с флагами `extra`.
fn done_as_anna(repo: &TempRepo, extra: &[&str]) -> Run {
    let mut args = vec!["work", "done", "w-050", "-m", "[FIX](cli): починка"];
    args.extend_from_slice(extra);
    repo.tool_env(&args, &[("DACC_EXECUTOR", "a-anna")])
}

fn review(repo: &TempRepo, sha: &str) {
    add_review_naming(repo, "v-001", "w-050", "a-sonnet", &[RESOLVED], sha);
}

/// Красный до правки: коммит содержимого несёт тест и правку, ревью называет его,
/// `work done` без путей приземляет коммит одного журнала; красный тест найден
/// сам на родителе коммита содержимого (до правки — `red-before-none-found`).
#[test]
fn a_journal_only_landing_takes_the_red_proof_from_the_content_commit() {
    let repo = repo("red-history-detect");
    let content = content_commit(&repo, "w-050");
    review(&repo, &content);

    let run = done_as_anna(&repo, &[]);
    work_support::assert_ok(&run);
    assert!(
        run.stdout
            .contains("red-before: detected probe::probe_was_red"),
        "{}",
        run.output()
    );
    let changed = repo.git(&["show", "--name-only", "--format=", "HEAD"]);
    assert_eq!(changed.trim(), "doc/journal.toml", "{changed}");
    let journal = journal_at_head(&repo);
    assert!(
        journal.contains("red_before = \"probe::probe_was_red\""),
        "{journal}"
    );
}

/// Названный `--red-before bin::fn` берёт тот же коммит.
#[test]
fn a_named_red_before_takes_the_same_commit() {
    let repo = repo("red-history-named");
    let content = content_commit(&repo, "w-050");
    review(&repo, &content);

    let run = done_as_anna(&repo, &["--red-before", "probe::probe_was_red"]);
    work_support::assert_ok(&run);
    let journal = journal_at_head(&repo);
    assert!(
        journal.contains("red_before = \"probe::probe_was_red\""),
        "{journal}"
    );
}

/// `work land` (приземляемый коммит — существующий, без содержимого) — тот же выбор.
#[test]
fn land_takes_the_proof_from_the_content_commit_too() {
    let repo = repo("red-history-land");
    let content = content_commit(&repo, "w-050");
    review(&repo, &content);
    repo.git(&[
        "commit",
        "--allow-empty",
        "-q",
        "-m",
        "[FIX](cli): приземляемый коммит",
        "-m",
        "Dacc-Work: w-050",
    ]);

    let run = land_as(&repo, "w-050", "a-anna");
    work_support::assert_ok(&run);
    let journal = journal_at_head(&repo);
    assert!(
        journal.contains("red_before = \"probe::probe_was_red\""),
        "{journal}"
    );
}

/// Правка раньше теста в другом коммите работы: доказательство снимается по диапазону
/// работы (родитель самого старого коммита, тестовый файл в состоянии приземления), и
/// тест, которому без правки не хватает функции, не собирается там. Сборка, которая не
/// прошла, в диапазоне красным не считается: отказ «не исполнен», а не красный
/// (один коммит содержимого прежнее правило сохраняет).
#[test]
fn a_test_that_does_not_build_without_the_fix_across_commits_is_not_run() {
    let repo = repo("red-history-build");
    fix(&repo);
    repo.git(&["add", "src/lib.rs"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[FIX](cli): правка",
        "-m",
        "Dacc-Work: w-050",
    ]);
    repo.commit_work("[TEST](cli): тест после правки", "w-050");
    let tests = head(&repo);
    review(&repo, &tests);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_as_anna(&repo, &[]);
    assert!(
        run.stdout.contains("red-before-not-run") && run.stdout.contains("do not build there"),
        "{}",
        run.output()
    );
    assert_refused_untouched(&repo, &run, &before, &journal);
}

/// Предок без трейлера этой работы не используется: тест с правкой лежит в коммите
/// другой работы, а коммит этой работы тестов не несёт — отказ называет правило.
#[test]
fn an_ancestor_without_the_trailer_of_the_work_is_not_used() {
    let repo = repo("red-history-other-work");
    content_commit(&repo, "w-001");
    repo.write(
        "src/lib.rs",
        "//! Probe crate for the full gate.\n\n/// Починено.\npub fn fixed() -> bool {\n    true\n}\n\n/// Ещё одна функция.\npub fn more() -> bool {\n    true\n}\n",
    );
    let own = commit_of(&repo, "w-050");
    review(&repo, &own);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_as_anna(&repo, &[]);
    assert!(
        run.stdout.contains("red-before-none-found"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("Dacc-Work: w-050"),
        "отказ называет правило: {}",
        run.output()
    );
    assert_refused_untouched(&repo, &run, &before, &journal);
}

fn commit_of(repo: &TempRepo, work: &str) -> String {
    repo.commit_work("[FEAT](cli): ещё одна функция", work);
    head(repo)
}
