//! Радиус Persistent требует вида «другой поставщик» (ADR-2026-066, работа
//! w-land-independence): поставщик агента — первый сегмент имени модели
//! (`claude-sonnet-5-5` и `claude-opus-5-5` — один поставщик claude, `mimo-…` —
//! другой). Это объявленный признак, не аттестация.

mod common;
mod done_support;
mod independence_support;
mod work_support;

use common::TempRepo;
use done_support::fix;
use independence_support::*;

/// Работа w-030 радиуса Persistent, начатая профилем a-opus.
fn started(name: &str) -> TempRepo {
    let repo = indep_repo(name, &[("w-030", Some("Persistent"))]);
    start(&repo, "w-030", "a-opus");
    repo
}

/// Содержание с красным тестом на родителе: Persistent требует RedBefore.
fn content(repo: &TempRepo) {
    fix(repo);
    repo.commit_work("[FIX](cli): починка", "w-030");
}

/// Другая модель того же поставщика — не другой поставщик.
#[test]
fn another_model_of_the_authors_vendor_is_refused() {
    let repo = started("indep-persistent-same-vendor");
    fix(&repo);
    add_review(&repo, "v-001", "w-030", "a-sonnet", &[RESOLVED]);
    content(&repo);

    let run = land_as(&repo, "w-030", "a-anna");
    assert_refused(&run, "review-not-independent");
    let out = run.output();
    assert!(out.contains("different-vendor"), "{out}");
    assert!(out.contains("reviewer vs author"), "{out}");
    assert!(out.contains("claude"), "{out}");
    assert_not_landed(&repo, "w-030");
}

/// Агент другого поставщика приземляет работу.
#[test]
fn an_agent_of_another_vendor_lands_the_work() {
    let repo = started("indep-persistent-lands");
    fix(&repo);
    // Красный тест обязан быть в приземляемом коммите, а проверка — называть коммит
    // истории: содержание откатано до записи проверки и возвращено приземляемым коммитом.
    add_review_then_reapply(
        &repo,
        "v-001",
        "w-030",
        "a-mimo",
        &[RESOLVED],
        &["src/lib.rs", "tests/probe.rs"],
    );
    content(&repo);

    let run = land_as(&repo, "w-030", "a-anna");
    work_support::assert_ok(&run);
}
