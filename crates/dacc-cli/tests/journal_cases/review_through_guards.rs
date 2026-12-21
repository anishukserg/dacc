//! Защиты границы привязки ревью (ADR-2026-080, работа w-review-binding-through,
//! находки ревью v-review-binding-through): настройка, которую разбор не
//! принимает, ослабляющим коммитом не считается; настройка git (`log.follow`) не
//! прячет слияние; границу не приземлил профиль без loosen; граница прощает только
//! привязку, а не ревью без поля `reviewed` и не отсутствие ревью; pre-push читает
//! отправляемую вершину, а не HEAD.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;
use crate::done_support;
use crate::independence_support;
use crate::push_support;
use crate::recheck_support;
use crate::through_support;

use common::Run;
use done_support::*;
use independence_support::*;
use recheck_support::*;
use through_support::*;

/// Коммит настройки, мимо хуков: хук commit-msg не читает ключ, который разбор не
/// принимает. Возвращает коммит.
fn raw_toml(repo: &common::TempRepo, text: &str) -> String {
    repo.write("dacc.toml", text);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): настройка",
        "-m",
        "Dacc-Work: w-001",
    ]);
    head(repo)
}

/// Настройка прежнего выпуска (`wip_limit`, с 1.0.0 разбор отказывает ей) и
/// коммит, который её убрал, ключа границы не трогали и ослабляющими не считаются:
/// граница, приземлённая держателем loosen, в силе.
#[test]
fn a_settings_commit_the_parser_rejects_is_no_loosening() {
    let repo = repo("through-unreadable");
    let base = head(&repo);
    raw_toml(&repo, "doctest_floor = \"0\"\nwip_limit = \"1\"\n");
    raw_toml(&repo, "doctest_floor = \"0\"\n");
    let journal = stale_landing(&repo, "w-010", "a-anna", &[RESOLVED]);
    boundary_in_force(&repo, &journal);
    assert_passes(&range_gate(&repo, &base));
}

/// Коммит, который ломает настройку (`wip_limit`) и вносит ключ, и коммит, который
/// настройку чинит и оставляет ключ: первый ключа не задаёт (его не разобрать), второй
/// судится, потому что нечитаемая старая сторона читается как «ключа нет». Никто их не
/// приземлил, граница не в силе, и отказ называет чинящий коммит.
#[test]
fn the_commit_that_repairs_the_settings_and_carries_the_key_is_judged() {
    let repo = repo("through-repair");
    let base = head(&repo);
    let journal = stale_landing(&repo, "w-010", "a-anna", &[RESOLVED]);
    let broken = format!(
        "doctest_floor = \"0\"\nwip_limit = \"1\"\nreview_binding_through = \"{journal}\"\n"
    );
    raw_toml(&repo, &broken);
    let repaired = raw_toml(&repo, &through_text(&journal));
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-not-durable");
    let named = format!("commit {}, which introduced", &repaired[..12]);
    assert!(run.stdout.contains(&named), "{}", run.output());
}

/// `log.follow = true` в настройке git: `git log -- <путь>` ведёт себя как
/// `--follow` и теряет слияния. Слияние, вносящее ключ, судится и с ней.
#[test]
fn a_merge_is_judged_when_log_follow_is_set() {
    let (repo, base) = evil_merge("through-merge-follow");
    repo.git(&["config", "log.follow", "true"]);
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-not-durable");
    assert!(
        run.stdout
            .contains("not landed by a profile holding the loosen right"),
        "{}",
        run.output()
    );
}

/// Событие landed ослабляющего коммита, дописанное руками от профиля без loosen,
/// границу не приземляет: приземление по снимку остаётся отказом, и текст называет
/// причину.
#[test]
fn a_hand_written_landing_by_a_profile_without_loosen_lands_nothing() {
    let repo = repo("through-no-holder");
    let base = head(&repo);
    let journal = stale_landing(&repo, "w-010", "a-anna", &[RESOLVED]);
    let key = declare(&repo, &journal);
    let tree = tree_of(&repo, "HEAD");
    forge(
        &repo,
        &events("w-002", "a-plain", &key, &tree, Some("a-plain")),
    );
    journal_commit(&repo);
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-not-durable");
    let out = run.output();
    assert!(out.contains("work w-010 has radius"), "{out}");
    assert!(
        out.contains("not landed by a profile holding the loosen right"),
        "{out}"
    );
}

/// Граница прощает привязку к дереву, а не ревью без поля `reviewed` и не
/// отсутствие ревью: обе остаются отказами, а приземление по снимку до границы
/// проходит.
#[test]
fn the_boundary_keeps_the_unbound_and_the_missing_reviews() {
    let repo = repo("through-unbound");
    let base = head(&repo);
    stale_landing(&repo, "w-010", "a-anna", &[RESOLVED]);
    landing(&repo, "w-011", "a-anna", &Review::Unbound);
    let tip = landing(&repo, "w-012", "a-anna", &Review::Missing);
    boundary_in_force(&repo, &tip);
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-unbound");
    let out = run.output();
    assert!(out.contains("work w-011 has radius"), "{out}");
    assert!(out.contains("names no commit"), "{out}");
    assert!(out.contains("work w-012 has radius"), "{out}");
    assert!(out.contains("no review! of the work"), "{out}");
    assert!(!out.contains("work w-010 has radius"), "{out}");
}

/// Проверка до push вершины `tip` при удалённой вершине `remote`.
fn push(repo: &common::TempRepo, tip: &str, remote: &str) -> Run {
    push_support::check(repo, tip, remote)
}

/// pre-push судит отправляемую вершину, а не HEAD: вершина с границей в силе при
/// HEAD без неё проходит пересмотр, а вершина без границы при HEAD с ней — нет.
#[test]
fn pre_push_reads_the_pushed_tip_not_head() {
    let repo = repo("through-push");
    // Без манифеста шаг зависимостей pre-push не запускает cargo-deny.
    repo.git(&["rm", "-q", "Cargo.toml"]);
    repo.commit_work("[CHORE](cli): без манифеста", "w-001");
    let base = head(&repo);
    let journal = stale_landing(&repo, "w-010", "a-anna", &[RESOLVED]);
    let without = head(&repo);
    let key = declare(&repo, &journal);
    let tree = tree_of(&repo, "HEAD");
    forge(
        &repo,
        &events("w-002", "a-loosener", &key, &tree, Some("a-loosener")),
    );
    journal_commit(&repo);
    let with = head(&repo);

    repo.git(&["checkout", "-q", &without]);
    let run = push(&repo, &with, &base);
    assert!(
        !run.stderr.contains("journal landing recheck"),
        "вершина с границей отказана по HEAD без неё: {}",
        run.output()
    );

    repo.git(&["checkout", "-q", &with]);
    let run = push(&repo, &without, &base);
    assert!(
        run.stderr.contains("journal landing recheck") && run.stderr.contains("w-010"),
        "вершина без границы прощена по HEAD с ней: {}",
        run.output()
    );
}
