//! Проверка привязана к проверенному дереву (ADR-2026-066, работа
//! w-review-binds-tree): `review!` называет коммит, который читал проверяющий
//! (`reviewed: Reviewed::Commit(CommitSha::new("…"))`), а приземление засчитывает
//! проверку, только если приземляемое дерево совпадает с деревом того коммита
//! или отличается лишь записями проверок, журналом и порождёнными файлами.
//! Иначе отказ `review-stale` с названием расхождения; запись без коммита —
//! отказ `review-unbound`.

mod common;
mod done_support;
mod independence_support;
mod work_support;

use common::TempRepo;
use done_support::{feature, fold_into_root, head, journal_at_head, LIB_AFTER};
use independence_support::*;

/// Код, дописанный после чтения проверяющим: тот же крейт, иной текст файла.
fn revised() -> String {
    format!("{LIB_AFTER}// правка после проверки\n")
}

/// Работа w-010 радиуса Crate, начатая a-opus.
fn started(name: &str) -> TempRepo {
    let repo = indep_repo(name, &[("w-010", Some("Crate"))]);
    start(&repo, "w-010", "a-opus");
    repo
}

/// То же с объявленными проектом порождёнными путями: каталог `gen`.
fn derived(name: &str) -> TempRepo {
    let repo = indep_repo(name, &[("w-010", Some("Crate"))]);
    let config = std::fs::read_to_string(repo.path("dacc.toml")).expect("dacc.toml");
    repo.write("dacc.toml", &format!("{config}derived_paths = \"gen\"\n"));
    fold_into_root(&repo);
    start(&repo, "w-010", "a-opus");
    repo
}

fn content(repo: &TempRepo) {
    repo.commit_work("[FEAT](cli): значение", "w-010");
}

/// Проверка прочитала `feature`, а код после неё изменился: расхождение — файл
/// `src/lib.rs`, не `tests/value.rs` и не сама запись проверки.
#[test]
fn code_changed_after_the_review_makes_it_stale() {
    let repo = started("bind-stale-code");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    repo.write("src/lib.rs", &revised());
    content(&repo);

    let run = land_as(&repo, "w-010", "a-anna");
    assert_refused(&run, "review-stale");
    let out = run.output();
    assert!(out.contains("v-001"), "{out}");
    assert!(out.contains("src/lib.rs"), "{out}");
    assert!(!out.contains("tests/value.rs"), "{out}");
    assert!(!out.contains("doc/review"), "{out}");
    assert!(out.contains("fix: "), "{out}");
    assert_not_landed(&repo, "w-010");
}

/// Перебазирование без иных правок не обесценивает проверку: коммит
/// проверенного состояния получил другой хэш и подвинутый журнал, дерево кода то же.
#[test]
fn a_rebase_that_moves_only_the_journal_keeps_the_review() {
    let repo = started("bind-rebase");
    let base = head(&repo);
    feature(&repo);
    content(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    let reviewed = head(&repo);
    let branch = repo.git(&["rev-parse", "--abbrev-ref", "HEAD"]);
    // Основа ушла вперёд: чужое событие в журнале.
    repo.git(&["checkout", "-q", "-b", "moved", &base]);
    start(&repo, "w-011", "a-opus");
    repo.git(&["checkout", "-q", branch.trim()]);
    repo.git(&["rebase", "-q", "moved"]);
    assert_ne!(head(&repo), reviewed, "перебазирование хэш сменило");
    repo.git(&[
        "commit",
        "--allow-empty",
        "-q",
        "-m",
        "[FEAT](cli): значение",
        "-m",
        "Dacc-Work: w-010",
    ]);

    let run = land_as(&repo, "w-010", "a-anna");
    work_support::assert_ok(&run);
}

/// Порождённый проектом файл, перепорождённый после проверки, не обесценивает её
/// (путь объявлен `derived_paths` в `dacc.toml` дерева родителя)...
#[test]
fn a_file_the_project_derives_does_not_make_the_review_stale() {
    let repo = derived("bind-derived");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    repo.write("gen/out.txt", "порождено\n");
    content(&repo);

    work_support::assert_ok(&land_as(&repo, "w-010", "a-anna"));
}

/// ...а такой же файл вне объявленных путей — расхождение, названное по имени.
#[test]
fn a_file_that_is_not_derived_makes_the_review_stale() {
    let repo = derived("bind-not-derived");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    repo.write("other/out.txt", "не порождено\n");
    content(&repo);

    let run = land_as(&repo, "w-010", "a-anna");
    assert_refused(&run, "review-stale");
    assert!(run.output().contains("other/out.txt"), "{}", run.output());
}

/// Запись прежней формы, без поля `reviewed`, новое приземление не засчитывает:
/// отказ `review-unbound` называет запись и поле.
#[test]
fn a_review_without_the_field_does_not_count_for_a_new_landing() {
    let repo = started("bind-legacy");
    feature(&repo);
    let reviewer = profile_reviewer("a-sonnet");
    write_review(&repo, "v-001", "w-010", &reviewer, &[RESOLVED]);
    commit_only(
        &repo,
        "doc/review/v-001.rs",
        "[PLAN](cli): проверка",
        "w-001",
    );
    content(&repo);

    let run = land_as(&repo, "w-010", "a-anna");
    assert_refused(&run, "review-unbound");
    let out = run.output();
    assert!(out.contains("v-001") && out.contains("reviewed"), "{out}");
    assert!(out.contains("fix: "), "{out}");
    assert_not_landed(&repo, "w-010");
}

/// Явное `Reviewed::Unbound` — то же: коммита запись не называет.
#[test]
fn an_explicitly_unbound_review_does_not_count() {
    let repo = started("bind-unbound");
    feature(&repo);
    let reviewer = profile_reviewer("a-sonnet");
    let text = review_text("v-001", "w-010", &reviewer, &[RESOLVED], None).replace(
        "    findings:",
        "    reviewed: Reviewed::Unbound,\n    findings:",
    );
    repo.write("doc/review/v-001.rs", &text);
    commit_only(
        &repo,
        "doc/review/v-001.rs",
        "[PLAN](cli): проверка",
        "w-001",
    );
    content(&repo);

    assert_refused(&land_as(&repo, "w-010", "a-anna"), "review-unbound");
}

/// Коммит, которого нет в репозитории, сравнить не с чем: проверка не
/// засчитывается, а причина названа.
#[test]
fn a_commit_the_repository_does_not_hold_is_stale() {
    let repo = started("bind-missing-commit");
    feature(&repo);
    let reviewer = profile_reviewer("a-sonnet");
    let missing = "0123456789abcdef0123456789abcdef01234567";
    let text = review_text("v-001", "w-010", &reviewer, &[RESOLVED], Some(missing));
    repo.write("doc/review/v-001.rs", &text);
    commit_only(
        &repo,
        "doc/review/v-001.rs",
        "[PLAN](cli): проверка",
        "w-001",
    );
    content(&repo);

    let run = land_as(&repo, "w-010", "a-anna");
    assert_refused(&run, "review-stale");
    let out = run.output();
    assert!(out.contains("0123456789ab"), "{out}");
    assert!(out.contains("not a commit of the repository"), "{out}");
}

/// Достаточно одной свежей проверки: устаревшая рядом с ней не мешает.
#[test]
fn a_current_review_counts_beside_a_stale_one() {
    let repo = started("bind-one-current");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    repo.write("src/lib.rs", &revised());
    add_review(&repo, "v-002", "w-010", "a-mimo", &[RESOLVED]);
    content(&repo);

    work_support::assert_ok(&land_as(&repo, "w-010", "a-anna"));
}

/// `work done` судит ту же привязку по дереву будущего коммита, и отказ не
/// оставляет следов: ни коммита, ни события.
#[test]
fn done_refuses_a_stale_review_and_leaves_no_trace() {
    let repo = started("bind-done-stale");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    repo.write("src/lib.rs", &revised());
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = repo.tool_env(
        &[
            "work",
            "done",
            "w-010",
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
        ],
        &[("DACC_EXECUTOR", "a-anna")],
    );
    assert_refused(&run, "review-stale");
    assert!(run.output().contains("src/lib.rs"), "{}", run.output());
    done_support::assert_refused_untouched(&repo, &run, &before, &journal);
}
