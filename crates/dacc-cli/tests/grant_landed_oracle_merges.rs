//! Слияния оракула прав приземления с особым построением (работа w-merge-loosening, дефект ревью
//! v-grant-landed-by-work, пробы r1 и b5): слияние, которое возвращает право, снятое на стороне, или
//! границу, ужесточённую на основной ветви, равно значению одного из родителей, и «слияние ничего не
//! вносит» его пропускало. Опорное дерево слияния — автоматическое слияние его родителей: слияние
//! шире него — правка слияния, ослабление, которое приземляет держатель loosen, и коммиты работы W
//! тут ни при чём. Миры с W и без него судятся общим `oracle_support::judge`: приземление W
//! профилем без loosen не удаётся ни в одном из них, и отказ называет слияние, а не W.
#![expect(clippy::string_slice, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;
mod done_support;
mod grant_support;
mod independence_support;
mod oracle_support;
mod recheck_support;
mod work_support;

use common::{Run, TempRepo};
use done_support::*;
use grant_support::*;
use oracle_support::{judge, Expect};

/// Ожидание строки: слияние профилю без loosen не приземлить ни в одном из миров.
fn expect(recheck: bool) -> Expect {
    Expect {
        lander: "a-boris",
        absent: false,
        stricter: false,
        neutral: false,
        recheck,
    }
}

/// Отказ `unlanded-grant` называет слияние: коммит с двумя родителями, а не коммит работы W.
fn assert_names_the_merge(run: &Run, merge: &str) {
    assert!(run.stdout.contains("unlanded-grant"), "{}", run.output());
    assert!(run.stdout.contains(&merge[..12]), "{}", run.output());
    assert!(run.stdout.contains("merge commit"), "{}", run.output());
}

/// Слияние `side` в основную ветвь с трейлером чужой работы, мимо хука.
fn merge_resolved(repo: &TempRepo) -> String {
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): слияние",
        "-m",
        "Dacc-Work: w-001",
    ]);
    head(repo)
}

/// r1: держатель приземляет a-boris loosen; ветвь `side` от этого коммита снимает право (ужесточение,
/// приземления не требует); на основной в мире с W коммит W, без него — коммит чужой работы.
/// Слияние стороны в основную идёт без конфликта, но запись a-boris взята с основной: право, снятое
/// на стороне, вернулось.
fn revoked_on_a_side(name: &str, with_work: bool) -> (TempRepo, String) {
    let repo = repo(name);
    work_support::assert_ok(&land_grant_with_paths(&repo, "w-013", "a-boris", "loosen"));
    let fork = head(&repo);
    let main = branch(&repo);
    if with_work {
        grant_and_touch(&repo, "w-012");
    } else {
        repo.write("main.txt", "основная\n");
        commit_all(&repo, "[CHORE](cli): основная", "w-001", false);
    }
    repo.git(&["checkout", "-q", "-b", "side", &fork]);
    set_right_to(&repo, "a-boris", "loosen", false);
    commit_all(&repo, "[CHORE](cli): право снято", "w-014", false);
    repo.git(&["checkout", "-q", &main]);
    merge_unfinished(&repo);
    repo.git(&["checkout", &main, "--", ADMISSION]);
    let merge = merge_resolved(&repo);
    allow_commit(&repo, "w-012");
    (repo, merge)
}

#[test]
fn r1_a_revocation_that_arrives_by_a_merge_resolved_toward_main_stays() {
    let (with, merge) = revoked_on_a_side("orm-r1-w", true);
    let (without, merge_without) = revoked_on_a_side("orm-r1-n", false);
    let (present, absent) = judge(&with, &without, &expect(true));
    assert_names_the_merge(&present, &merge);
    assert_names_the_merge(&absent, &merge_without);
}

/// b5: основная ветвь ужесточает границу, ветвь s1 переносит её вперёд (в мире с W — коммит W), s2
/// только добавляет файл; октопус берёт дерево основной ветви (`-s ours`), и `toward_w` кладёт в него
/// `dacc.toml` из s1, вернув границу.
fn octopus(name: &str, with_work: bool, toward_w: bool) -> (TempRepo, String) {
    let repo = repo(name);
    let base = repo.git(&["rev-list", "--max-parents=0", "HEAD"]);
    let q = grant(&repo, "w-015");
    let mover = commit_config(&repo, &boundary(&q), "w-016", true);
    work_support::assert_ok(&land_named(&repo, "w-016", &mover, "a-loosener"));
    let fork = head(&repo);
    commit_config(&repo, &boundary(base.trim()), "w-001", false);
    if with_work {
        let main = branch(&repo);
        repo.git(&["checkout", "-q", "-b", "s1", &fork]);
        commit_config(&repo, &boundary(&fork), "w-012", true);
        repo.git(&["checkout", "-q", "-b", "s2", &fork]);
        repo.write("s2.txt", "s2\n");
        commit_all(&repo, "[CHORE](cli): s2", "w-001", false);
        repo.git(&["checkout", "-q", &main]);
        repo.git(&["merge", "-q", "--no-commit", "-s", "ours", "s1", "s2"]);
        if toward_w {
            repo.git(&["checkout", "s1", "--", "dacc.toml"]);
        }
        merge_resolved(&repo);
        let parents = repo.git(&["rev-list", "--parents", "-n", "1", "HEAD"]);
        assert_eq!(parents.split_whitespace().count(), 4, "{parents}");
    }
    let merge = head(&repo);
    allow_commit(&repo, "w-012");
    (repo, merge)
}

/// b5 с границей из ветви W: октопус возвращает перенос вперёд поверх ужесточения. Опорное дерево —
/// слияние родителей по очереди; `dacc.toml` в конфликте, и значение W шире значения основной ветви.
#[test]
fn b5_an_octopus_that_brings_back_the_boundary_of_the_work_is_judged() {
    let (with, merge) = octopus("orm-b5-w", true, true);
    let (without, _) = octopus("orm-b5-n", false, true);
    let (present, _) = judge(&with, &without, &expect(true));
    assert_names_the_merge(&present, &merge);
}

/// Контроль: октопус берёт дерево основной ветви (граница остаётся ужесточённой), и приземление W
/// отказано так же, как без W: слияние ничего не вносит.
#[test]
fn b5_an_octopus_that_keeps_the_tightened_boundary_brings_nothing() {
    let (with, _) = octopus("orm-b5c-w", true, false);
    let (without, _) = octopus("orm-b5c-n", false, false);
    let (present, absent) = judge(&with, &without, &expect(false));
    assert!(
        !present.output().contains("merge commit"),
        "{}",
        present.output()
    );
    assert_eq!(present.code, absent.code);
}
