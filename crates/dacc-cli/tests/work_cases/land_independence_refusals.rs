//! Отказы приземления по независимости проверки (ADR-2026-066, работа
//! w-land-independence): `review-missing`, `review-not-independent`,
//! `review-open-findings` — каждый с причиной в тексте и строкой исправления.
//! Проверки читают дерево ДО приземляемого коммита: запись `review!` из самого
//! коммита не считается.

use crate::common;
use crate::done_support;
use crate::independence_support;
use crate::work_support;

use common::TempRepo;
use done_support::feature;
use independence_support::*;

/// Работа w-010 радиуса Crate, начатая a-opus; w-011 радиуса Local; w-013 Crate.
fn repo(name: &str) -> TempRepo {
    let repo = indep_repo(
        name,
        &[
            ("w-010", Some("Crate")),
            ("w-011", Some("Local")),
            ("w-013", Some("Crate")),
        ],
    );
    start(&repo, "w-010", "a-opus");
    repo
}

fn content(repo: &TempRepo, work: &str) {
    feature(repo);
    repo.commit_work("[FEAT](cli): значение", work);
}

/// Работа радиуса Crate без записи review! не приземляется; отказ называет
/// требуемый вид, а код — `review-missing`.
#[test]
fn a_work_without_any_review_is_refused_naming_the_kind() {
    let repo = repo("indep-missing");
    content(&repo, "w-010");

    let run = land_as(&repo, "w-010", "a-anna");
    assert_refused(&run, "review-missing");
    let out = run.output();
    assert!(out.contains("different-identity"), "{out}");
    assert!(out.contains("radius crate"), "{out}");
    assert!(out.contains("w-010"), "{out}");
    assert_not_landed(&repo, "w-010");
}

/// Отказ несёт строку исправления: машинный ответ называет код и fix.
#[test]
fn the_refusal_carries_a_fix_line() {
    let repo = repo("indep-fix-line");
    content(&repo, "w-010");

    let run = repo.tool_env(
        &["work", "land", "w-010", "--format", "json"],
        &[("DACC_EXECUTOR", "a-anna")],
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("\"code\":\"review-missing\""),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("review!"), "{}", run.output());
    let text = land_as(&repo, "w-010", "a-anna").output();
    assert!(text.contains("fix: "), "{text}");
}

/// Запись review! из самого приземляемого коммита не считается: она читается
/// только из дерева родителя.
#[test]
fn a_review_added_in_the_landed_commit_does_not_count() {
    let repo = repo("indep-same-commit");
    write_review(
        &repo,
        "v-001",
        "w-010",
        &profile_reviewer("a-sonnet"),
        &[RESOLVED],
    );
    content(&repo, "w-010");

    let run = land_as(&repo, "w-010", "a-anna");
    assert_refused(&run, "review-missing");
    assert_not_landed(&repo, "w-010");
}

/// Проверка другой работы не считается.
#[test]
fn a_review_of_another_work_does_not_count() {
    let repo = repo("indep-other-work");
    feature(&repo);
    add_review(&repo, "v-001", "w-013", "a-sonnet", &[RESOLVED]);
    content(&repo, "w-010");

    let run = land_as(&repo, "w-010", "a-anna");
    assert_refused(&run, "review-missing");
}

/// Проверяющий вне профилей (Outside) не считается никогда.
#[test]
fn an_outside_reviewer_never_counts() {
    let repo = repo("indep-outside");
    write_review(
        &repo,
        "v-001",
        "w-010",
        "Reviewer::Outside { name: NonEmptyStr::new(\"Посторонний\") }",
        &[RESOLVED],
    );
    repo.commit_work("[PLAN](cli): проверка", "w-001");
    content(&repo, "w-010");

    let run = land_as(&repo, "w-010", "a-anna");
    assert_refused(&run, "review-not-independent");
    let out = run.output();
    assert!(out.contains("v-001"), "{out}");
    assert!(out.contains("Outside"), "{out}");
}

/// Профиль проверяющего без записи допуска не сопоставим ни с кем.
#[test]
fn a_reviewer_profile_without_a_record_is_refused() {
    let repo = repo("indep-unknown-reviewer");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-nobody", &[RESOLVED]);
    content(&repo, "w-010");

    let run = land_as(&repo, "w-010", "a-anna");
    assert_refused(&run, "review-not-independent");
    assert!(
        run.output().contains("a-nobody") && run.output().contains("no admission record"),
        "{}",
        run.output()
    );
}

/// Захват без исполнителя (прежний started): автор неизвестен, сравнение с
/// автором не сделать — отказ называет это, а не молча слабеет до приземляющего.
#[test]
fn an_author_the_journal_does_not_name_is_refused() {
    let repo = indep_repo("indep-unknown-author", &[("w-010", Some("Crate"))]);
    repo.write(
        "doc/journal.toml",
        "[[events]]\nevent = \"started\"\nwork = \"w-010\"\nat = \"2026-10-10T10:00:00Z\"\n",
    );
    repo.commit_work("[PLAN](cli): захват работы", "w-001");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    content(&repo, "w-010");

    let run = land_as(&repo, "w-010", "a-anna");
    assert_refused(&run, "review-not-independent");
    let out = run.output();
    assert!(out.contains("author is unknown"), "{out}");
    assert!(out.contains("reviewer vs author"), "{out}");
}

/// Открытая находка в любой проверке работы — отказ; он называет проверку и
/// число открытых находок, даже когда другая проверка подходит.
#[test]
fn an_open_finding_refuses_naming_the_review_and_the_count() {
    let repo = repo("indep-open");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    add_review(&repo, "v-002", "w-010", "a-twin", &[OPEN, RESOLVED, OPEN]);
    content(&repo, "w-010");

    let run = land_as(&repo, "w-010", "a-anna");
    assert_refused(&run, "review-open-findings");
    let out = run.output();
    assert!(out.contains("v-002"), "{out}");
    assert!(out.contains("2 open"), "{out}");
    assert!(!out.contains("v-001"), "{out}");
    assert_not_landed(&repo, "w-010");
}

/// Находка, решённая с указанием как, не мешает; слово об открытой находке в
/// тексте находки не считается открытой.
#[test]
fn resolved_findings_and_words_in_text_do_not_block() {
    let repo = repo("indep-resolved");
    feature(&repo);
    let reviewer = profile_reviewer("a-sonnet");
    let text = review_text(
        "v-001",
        "w-010",
        &reviewer,
        &[RESOLVED],
        Some(&snapshot(&repo, "w-010")),
    )
    .replace(
        "Находка.",
        "Состояние FindingState::Open в тексте — не состояние.",
    );
    repo.write("doc/review/v-001.rs", &text);
    commit_only(
        &repo,
        "doc/review/v-001.rs",
        "[PLAN](cli): проверка",
        "w-001",
    );
    content(&repo, "w-010");

    let run = land_as(&repo, "w-010", "a-anna");
    work_support::assert_ok(&run);
}

/// Радиус Local требует лишь «не автор», выше которого приземление ничего не
/// требует: проверка не нужна. (Работы без поля radius приземляют сценарии
/// остальных файлов — они прежде не требовали проверки и не требуют.)
#[test]
fn a_local_work_needs_no_review() {
    let repo = repo("indep-local");
    start(&repo, "w-011", "a-opus");
    content(&repo, "w-011");
    work_support::assert_ok(&land_as(&repo, "w-011", "a-anna"));
}
