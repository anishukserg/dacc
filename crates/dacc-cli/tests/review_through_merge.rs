//! Граница привязки ревью и слияние (ADR-2026-080, работа w-merge-loosening, дефект ревью
//! v-grant-landed-by-work): слияние, разрешённое в сторону, ответвлённую до переноса границы назад,
//! возвращает прежнее значение ключа `review_binding_through`. Значение слияния равно значению
//! одного из родителей, и правило «слияние, равное родителю, ничего не вносит» (`inherits_key`) его
//! пропускало: граница, ужесточённая на основной ветви, снова прощала приземления. Опорное дерево
//! слияния — автоматическое слияние его родителей, и перенос вперёд против него — ручка слияния:
//! граница не в силе, пока слияние не приземлил держатель loosen. Слияние без правок при
//! разрешении ключа не меняет и границу не трогает.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 5 мест на 2026-12-15")]

mod common;
mod done_support;
mod independence_support;
mod recheck_support;
mod through_support;
mod work_support;

use common::TempRepo;
use done_support::*;
use independence_support::*;
use recheck_support::*;
use through_support::*;

fn branch(repo: &TempRepo) -> String {
    repo.git(&["rev-parse", "--abbrev-ref", "HEAD"])
        .trim()
        .to_owned()
}

/// Слияние идущее закончено мимо хука, трейлер работы w-020.
fn conclude(repo: &TempRepo) -> String {
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): слияние",
        "-m",
        "Dacc-Work: w-020",
    ]);
    head(repo)
}

/// Граница введена и приземлена держателем (прощает приземление w-010), затем на основной ветви
/// возвращена к основе (ужесточение), а ветвь `side`, ответвлённая до этого, вливается в основную.
/// Возвращает репозиторий, основу диапазона и ветвь, с которой идёт слияние. `toward_side` кладёт в
/// слияние `dacc.toml` стороны, то есть прежнее значение ключа; без него слияние ключа не трогает.
fn tightened(name: &str, toward_side: bool, parents: usize) -> (TempRepo, String, String) {
    let repo = repo(name);
    let base = head(&repo);
    let journal = stale_landing(&repo, "w-010", "a-anna", &[RESOLVED]);
    boundary_in_force(&repo, &journal);
    assert_passes(&range_gate(&repo, &base));
    let (fork, main) = (head(&repo), branch(&repo));
    commit_toml(&repo, &through_text(&base), "w-001");
    let sides: Vec<String> = (1..parents).map(|n| format!("side{n}")).collect();
    for side in &sides {
        repo.git(&["checkout", "-q", "-b", side, &fork]);
        repo.write(&format!("notes-{side}.txt"), "сторона\n");
        repo.commit_work("[CHORE](cli): сторона", "w-001");
    }
    repo.git(&["checkout", "-q", &main]);
    let mut args = vec!["merge", "-q", "--no-commit"];
    args.extend(sides.iter().map(String::as_str));
    repo.git(&args);
    if toward_side {
        repo.git(&["checkout", "side1", "--", "dacc.toml"]);
    }
    let merge = conclude(&repo);
    (repo, base, merge)
}

/// Слияние, которое вернуло прежнее значение ключа: граница не в силе, пока слияние не приземлил
/// держатель loosen, и пересмотр называет слияние. Прежде значение слияния равно значению стороны,
/// слияние наследовало ключ, и граница оставалась в силе.
#[test]
fn a_merge_that_brings_back_a_tightened_boundary_is_judged() {
    let (repo, base, merge) = tightened("through-back", true, 2);
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-not-durable");
    assert!(
        run.stdout
            .contains("not landed by a profile holding the loosen right"),
        "{}",
        run.output()
    );
    let named = format!("commit {}, which introduced", &merge[..12]);
    assert!(run.stdout.contains(&named), "{}", run.output());

    // Держатель приземляет слияние: перенос вперёд при разрешении принят, граница в силе.
    let run = repo.tool_env(
        &["work", "land", "w-020", "--commit", &merge],
        &[("DACC_EXECUTOR", "a-loosener")],
    );
    work_support::assert_ok(&run);
    assert_passes(&range_gate(&repo, &base));
}

/// Слияние работы приземляется ритуалом решения 79 (содержимое закоммичено, `work done` без путей):
/// приземление судит слияние работы (`work_range::with_merges`) и покрывает его, и пересмотр границы
/// считает его приземлённым держателем так же. Прежде пересмотр искал покрытие среди коммитов без
/// слияний, держатель приземлял W ритуалом, а граница всё равно не была в силе и называла слияние:
/// `work land --commit <слияние>` после этого отказан (работа приземлена), выхода не было.
#[test]
fn a_merge_of_the_work_landed_by_the_ritual_makes_the_boundary_hold() {
    let (repo, base, merge) = tightened("through-ritual", true, 2);
    let run = range_gate(&repo, &base);
    let named = format!("commit {}, which introduced", &merge[..12]);
    assert!(
        run.stdout.contains(&named),
        "до приземления: {}",
        run.output()
    );

    repo.write("notes-w020.txt", "содержание\n");
    repo.commit_work("[CHORE](cli): содержание", "w-020");
    work_support::assert_ok(&land_work(&repo, "w-020", "a-loosener"));
    assert_passes(&range_gate(&repo, &base));
}

/// Профиль без права loosen слияние ритуалом не приземляет: граница не в силе, как была.
#[test]
fn a_merge_of_the_work_landed_without_loosen_leaves_the_boundary_out() {
    let (repo, base, merge) = tightened("through-ritual-denied", true, 2);
    repo.write("notes-w020.txt", "содержание\n");
    repo.commit_work("[CHORE](cli): содержание", "w-020");
    let run = land_work(&repo, "w-020", "a-anna");
    assert_ne!(run.code, 0, "{}", run.output());
    let run = range_gate(&repo, &base);
    assert_ne!(run.code, 0, "{}", run.output());
    assert!(run.stdout.contains(&merge[..12]), "{}", run.output());
}

/// Октопус, который взял `dacc.toml` стороны: то же самое с тремя родителями.
#[test]
fn an_octopus_that_brings_back_a_tightened_boundary_is_judged() {
    let (repo, base, merge) = tightened("through-back-octopus", true, 3);
    let parents = repo.git(&["rev-list", "--parents", "-n", "1", "HEAD"]);
    assert_eq!(parents.split_whitespace().count(), 4, "{parents}");
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-not-durable");
    let named = format!("commit {}, which introduced", &merge[..12]);
    assert!(run.stdout.contains(&named), "{}", run.output());
}

/// Контроль: то же слияние без правки ключ не меняет, граница остаётся на основе, где она ужесточена:
/// приземление w-010 снова судится по привязке ревью, и в отказе нет слияния и границы.
#[test]
fn a_merge_that_leaves_the_tightened_boundary_alone_is_not_judged() {
    let (repo, base, merge) = tightened("through-back-clean", false, 2);
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-not-durable");
    assert!(!run.stdout.contains(&merge[..12]), "{}", run.output());
    assert!(
        !run.stdout.contains("does not apply"),
        "слияние без правки названо границей: {}",
        run.output()
    );
}
