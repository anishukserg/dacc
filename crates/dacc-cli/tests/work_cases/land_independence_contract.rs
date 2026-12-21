//! Радиус Contract требует вида «другая модель» (ADR-2026-066, работа
//! w-land-independence): у агентов модели проверяющего и автора различны, а
//! человек отличается от любого агента. Другое имя агента на той же модели —
//! другая идентичность, но не другая модель.

use crate::common;
use crate::done_support;
use crate::independence_support;
use crate::work_support;

use common::TempRepo;
use done_support::feature;
use independence_support::*;

/// Работа w-020 радиуса Contract, начатая профилем a-opus.
fn started(name: &str) -> TempRepo {
    let repo = indep_repo(name, &[("w-020", Some("Contract"))]);
    start(&repo, "w-020", "a-opus");
    repo
}

fn content(repo: &TempRepo) {
    feature(repo);
    repo.commit_work("[FEAT](cli): значение", "w-020");
}

/// Другое имя агента на той же модели не проходит: модель автора совпадает.
#[test]
fn another_agent_on_the_authors_model_is_refused() {
    let repo = started("indep-contract-same-model");
    feature(&repo);
    add_review(&repo, "v-001", "w-020", "a-twin", &[RESOLVED]);
    content(&repo);

    let run = land_as(&repo, "w-020", "a-anna");
    assert_refused(&run, "review-not-independent");
    let out = run.output();
    assert!(out.contains("different-model"), "{out}");
    assert!(out.contains("reviewer vs author"), "{out}");
    assert!(out.contains("claude-opus-5-5"), "{out}");
    assert_not_landed(&repo, "w-020");
}

/// Приземляющий агент той же модели, что проверяющий, тоже отказывает:
/// сравнение с приземляющим не слабее сравнения с автором.
#[test]
fn the_landing_agent_on_the_reviewers_model_is_refused() {
    let repo = started("indep-contract-landing-model");
    feature(&repo);
    add_review(&repo, "v-001", "w-020", "a-mimo", &[RESOLVED]);
    content(&repo);
    // Приземляющий a-mimo: та же модель, что у проверяющего a-mimo.
    let run = land_as(&repo, "w-020", "a-mimo");
    assert_refused(&run, "review-not-independent");
    assert!(
        run.output().contains("reviewer vs landing executor"),
        "{}",
        run.output()
    );
}

/// Человек отличается от любого агента: проверяющий a-boris приземляет работу
/// агента a-opus.
#[test]
fn a_human_reviewer_is_a_different_model_from_any_agent() {
    let repo = started("indep-contract-human");
    feature(&repo);
    add_review(&repo, "v-001", "w-020", "a-boris", &[RESOLVED]);
    content(&repo);

    let run = land_as(&repo, "w-020", "a-anna");
    work_support::assert_ok(&run);
}
