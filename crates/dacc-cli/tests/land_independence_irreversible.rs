//! Радиус Irreversible требует вида «две подписи человека» (ADR-2026-066, работа
//! w-land-independence): проверяющий и приземляющий — разные люди; подпись
//! агента подписью человека не считается. Автор может быть агентом.

mod common;
mod done_support;
mod independence_support;
mod work_support;

use common::TempRepo;
use done_support::fix;
use independence_support::*;

/// Работа w-040 радиуса Irreversible, начатая агентом a-opus.
fn started(name: &str) -> TempRepo {
    let repo = indep_repo(name, &[("w-040", Some("Irreversible"))]);
    start(&repo, "w-040", "a-opus");
    repo
}

fn content(repo: &TempRepo) {
    fix(repo);
    repo.commit_work("[FIX](cli): починка", "w-040");
}

/// Проверяющий-агент не подпись человека.
#[test]
fn an_agent_reviewer_is_not_a_human_signature() {
    let repo = started("indep-irreversible-agent-reviewer");
    fix(&repo);
    add_review(&repo, "v-001", "w-040", "a-mimo", &[RESOLVED]);
    content(&repo);

    let run = land_as(&repo, "w-040", "a-anna");
    assert_refused(&run, "review-not-independent");
    let out = run.output();
    assert!(out.contains("two-humans"), "{out}");
    assert!(out.contains("reviewer vs landing executor"), "{out}");
    assert!(out.contains("not a human"), "{out}");
    assert_not_landed(&repo, "w-040");
}

/// Приземляющий-агент не подпись человека, даже при проверяющем-человеке.
#[test]
fn an_agent_landing_executor_is_not_a_human_signature() {
    let repo = started("indep-irreversible-agent-landing");
    fix(&repo);
    add_review(&repo, "v-001", "w-040", "a-boris", &[RESOLVED]);
    content(&repo);

    let run = land_as(&repo, "w-040", "a-opus");
    assert_refused(&run, "review-not-independent");
    let out = run.output();
    assert!(out.contains("two-humans"), "{out}");
    assert!(
        out.contains("landing executor") && out.contains("not a human"),
        "{out}"
    );
}

/// Один человек под двумя профилями — одна подпись.
#[test]
fn one_human_under_two_profiles_is_one_signature() {
    let repo = started("indep-irreversible-one-human");
    fix(&repo);
    add_review(&repo, "v-001", "w-040", "a-anna2", &[RESOLVED]);
    content(&repo);

    let run = land_as(&repo, "w-040", "a-anna");
    assert_refused(&run, "review-not-independent");
    assert!(
        run.output().contains("reviewer vs landing executor"),
        "{}",
        run.output()
    );
}

/// Два разных человека приземляют работу агента.
#[test]
fn two_different_humans_land_the_work() {
    let repo = started("indep-irreversible-lands");
    fix(&repo);
    // Красный тест обязан быть в приземляемом коммите, а проверка — называть коммит
    // истории: содержание откатано до записи проверки и возвращено приземляемым коммитом.
    add_review_then_reapply(
        &repo,
        "v-001",
        "w-040",
        "a-boris",
        &[RESOLVED],
        &["src/lib.rs", "tests/probe.rs"],
    );
    content(&repo);

    let run = land_as(&repo, "w-040", "a-anna");
    work_support::assert_ok(&run);
}
