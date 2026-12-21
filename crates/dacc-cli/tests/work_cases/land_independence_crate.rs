//! Радиус Crate требует вид независимости «другая идентичность» (ADR-2026-066,
//! работа w-land-independence): проверяющий — другой человек, а у агента — другая
//! пара (имя, модель), чем у автора (исполнителя события started) и чем у
//! приземляющего. Два профиля одного агента — одна идентичность.

use crate::common;
use crate::done_support;
use crate::independence_support;
use crate::work_support;

use common::TempRepo;
use done_support::feature;
use independence_support::*;

/// Работа w-010 радиуса Crate, начатая профилем a-opus.
fn started(name: &str) -> TempRepo {
    let repo = indep_repo(name, &[("w-010", Some("Crate"))]);
    start(&repo, "w-010", "a-opus");
    repo
}

/// Содержание работы закоммичено с трейлером.
fn content(repo: &TempRepo) {
    feature(repo);
    repo.commit_work("[FEAT](cli): значение", "w-010");
}

/// Другой профиль того же агента — не другая идентичность: отказ называет
/// сравнение проверяющего с автором.
#[test]
fn a_second_profile_of_the_authors_identity_is_refused() {
    let repo = started("indep-crate-same-identity");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-opus2", &[RESOLVED]);
    content(&repo);

    let run = land_as(&repo, "w-010", "a-anna");
    assert_refused(&run, "review-not-independent");
    let out = run.output();
    assert!(out.contains("different-identity"), "{out}");
    assert!(out.contains("reviewer vs author"), "{out}");
    assert!(out.contains("a-opus2") && out.contains("a-opus"), "{out}");
    assert_not_landed(&repo, "w-010");
}

/// Проверяющий, он же приземляющий, не независим от приземляющего: сравнение
/// с приземляющим названо отдельно от сравнения с автором.
#[test]
fn the_reviewer_who_lands_is_refused() {
    let repo = started("indep-crate-reviewer-lands");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-anna", &[RESOLVED]);
    content(&repo);

    let run = land_as(&repo, "w-010", "a-anna");
    assert_refused(&run, "review-not-independent");
    let out = run.output();
    assert!(out.contains("reviewer vs landing executor"), "{out}");
    assert!(!out.contains("reviewer vs author"), "{out}");
    assert_not_landed(&repo, "w-010");
}

/// Тот же человек под вторым профилем — та же идентичность приземляющего.
#[test]
fn a_second_profile_of_the_landing_human_is_refused() {
    let repo = started("indep-crate-same-human");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-anna2", &[RESOLVED]);
    content(&repo);

    let run = land_as(&repo, "w-010", "a-anna");
    assert_refused(&run, "review-not-independent");
    assert!(
        run.output().contains("reviewer vs landing executor"),
        "{}",
        run.output()
    );
}

/// Та же модель при другой модели пары (имя, модель) достаточно различна для
/// Crate: проверяющий a-sonnet приземляет работу автора a-opus под a-anna.
#[test]
fn a_different_identity_lands_the_work() {
    let repo = started("indep-crate-lands");
    feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    content(&repo);

    let run = land_as(&repo, "w-010", "a-anna");
    work_support::assert_ok(&run);
    let journal = done_support::journal_at_head(&repo);
    assert!(
        journal.contains("event = \"landed\"\nwork = \"w-010\""),
        "{journal}"
    );
}
