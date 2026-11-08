//! Слияние и выдача прав (работа w-grant-landed-by-work, ревью v-grant-landed-by-work).
//! Слияние вносит выдачу права или перенос границы, если расширяет их против каждого
//! родителя: правка при разрешении слияния. Такую выдачу одобряет приземление,
//! которое названо её коммитом и судило её теми же ручками (`loosening::commit_knobs`,
//! в нём слияние сравнивается с каждым родителем): право loosen обязательно, как у
//! выдачи в обычном коммите. Слияние, которое лишь объединяет выдачи сторон, ничего
//! не вносит: коммит каждой стороны судится сам.

mod common;
mod done_support;
mod grant_support;
mod independence_support;
mod recheck_support;
mod work_support;

use common::TempRepo;
use done_support::*;
use grant_support::*;
use independence_support::*;

/// Ветки расходятся: сторона получает коммит `side.txt`; слияние стороны не закончено,
/// и правка записи профиля при разрешении слияния ложится в слияние.
fn unfinished_merge(repo: &TempRepo) {
    diverge(repo, |repo| {
        repo.write("side.txt", "сторона\n");
        repo.commit_work("[CHORE](cli): сторона", "w-001");
    });
    merge_unfinished(repo);
}

/// Профиль a-boris, у которого есть право landing и нет loosen, выдаёт себе loosen при
/// разрешении слияния, и приземляет слияние сам: приземление его не судит, потому что
/// ручки слияния пусты. Теперь `work land` слияния, как коммита с выдачей, требует loosen.
#[test]
fn a_merge_that_grants_a_right_is_not_landed_without_the_loosen_right() {
    let repo = repo("grant-merge-denied");
    unfinished_merge(&repo);
    widen(&repo);
    let merge = conclude_merge(&repo, "w-012");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = land_as(&repo, "w-012", "a-boris");
    assert_refused(&run, "loosen-denied");
    assert!(
        run.stdout.contains("admission a-boris: loosen"),
        "{}",
        run.output()
    );
    assert_refused_untouched(&repo, &run, &before, &journal);

    let next = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &next, &merge, "w-012", &before, &journal);
}

/// Держатель loosen приземляет слияние, названное хэшем: выдача слияния в силе, и профиль
/// приземляет следующую работу сам.
#[test]
fn a_merge_that_grants_a_right_is_in_force_once_a_holder_lands_it() {
    let repo = repo("grant-merge-landed");
    unfinished_merge(&repo);
    widen(&repo);
    conclude_merge(&repo, "w-012");

    work_support::assert_ok(&land_as(&repo, "w-012", "a-loosener"));
    assert_lands(&loosen_done(&repo, "w-011", "a-boris"));
}

/// Слияние объединяет две приземлённые выдачи одного профиля: сторона основной ветви выдала
/// право landing, сторона `side` — loosen, слияние разрешает конфликт строки прав обоими.
/// Против каждого родителя оно расширяет разное, одного и того же права нет, и слияние
/// ничего не вносит: до правки оно отказывало `unlanded-grant`.
#[test]
fn a_merge_that_only_unites_two_landed_grants_of_one_profile_is_not_judged() {
    let repo = repo("grant-merge-union");
    let main = branch(&repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    grant_right(&repo, "w-013", "a-nolanding", "loosen");
    content(&repo, "w-013");
    repo.git(&["checkout", "-q", &main]);
    work_support::assert_ok(&land_grant_with_paths(
        &repo,
        "w-012",
        "a-nolanding",
        "landing",
    ));

    let merged = repo.git_code(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    assert_eq!(merged, 1, "контроль: строка прав в конфликте");
    // Конфликт строки прав: записи основной ветви и стороны объединяются.
    repo.write(
        "doc/admission/a-nolanding.rs",
        &recheck_support::profile("a-nolanding", true, true),
    );
    conclude_merge(&repo, "w-001");
    // Сторона приземлена после слияния: её коммит достижим из родителя приземления.
    work_support::assert_ok(&repo.tool_env(
        &["work", "done", "w-013", "-m", "[FEAT](cli): приземление"],
        &[("DACC_EXECUTOR", "a-loosener")],
    ));

    assert_lands(&loosen_done(&repo, "w-011", "a-nolanding"));
}

/// Диапазонная проверка сообщений судит слияние, которое выдаёт право против каждого
/// родителя: без `Dacc-Loosen` — `loosening-unstated`, как у обычного коммита.
#[test]
fn msg_check_range_judges_a_merge_that_grants_a_right() {
    let repo = repo("grant-merge-msg-check");
    let base = head(&repo);
    unfinished_merge(&repo);
    widen(&repo);
    conclude_merge(&repo, "w-012");
    let range = format!("{base}..HEAD");

    let run = repo.tool(&["msg-check", "--range", &range]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.output().contains("loosening-unstated"),
        "{}",
        run.output()
    );
    assert!(
        run.output().contains("admission a-boris: loosen"),
        "{}",
        run.output()
    );

    repo.git(&[
        "commit",
        "--amend",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): слияние стороны",
        "-m",
        &format!("Dacc-Work: w-012\n{LOOSEN}"),
    ]);
    let run = repo.tool(&["msg-check", "--range", &range]);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Слияние внутри работы, которое при разрешении выдаёт право, судит и покрывает приземление
/// самой работы: держатель приземляет её ритуалом, выдача слияния в силе, и профиль приземляет
/// следующую работу сам. До правки слияние оставалось без приземления (коммиты работы слияний не
/// содержат), а совет приземлить его по имени отказывал: работа уже приземлена.
#[test]
fn a_merge_inside_a_work_landed_by_the_ritual_is_judged_and_in_force() {
    let repo = repo("grant-merge-in-work-ritual");
    merge_granting(&repo, "w-012");
    allow_commit(&repo, "w-012");

    work_support::assert_ok(&done_by(&repo, "w-012", "a-loosener"));
    assert_lands(&loosen_more(&repo, "w-011", "a-boris"));
}

/// Нападение: профиль без loosen приземляет работу, слияние которой выдаёт ему право. Слияние —
/// коммит работы, его выдача не служит приземлению правом, и приземление отказано, называя
/// слияние.
#[test]
fn a_profile_without_loosen_does_not_land_a_work_whose_merge_grants_it_the_right() {
    let repo = repo("grant-merge-in-work-attack");
    let merge = merge_granting(&repo, "w-012");
    allow_commit(&repo, "w-012");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_by(&repo, "w-012", "a-boris");
    assert_refused(&run, "loosen-denied");
    assert!(
        run.stdout
            .contains(&format!("granted by commit {} of work w-012", &merge[..12])),
        "{}",
        run.output()
    );
    assert_refused_untouched(&repo, &run, &before, &journal);
}

/// Слияние с трейлером работы, которая уже приземлена, остаётся без приземления, и совет не
/// называет команду, которая не пройдёт: `work land w-012 --commit <слияние>` отказана, работа
/// приземлена один раз.
#[test]
fn the_advice_for_a_merge_of_a_landed_work_names_no_landing_that_cannot_succeed() {
    let repo = repo("grant-merge-after-landing");
    let content = content(&repo, "w-012");
    work_support::assert_ok(&land(&repo, "w-012", &content));
    let merge = merge_granting(&repo, "w-012");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let next = loosen_more(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &next, &merge, "w-012", &before, &journal);
    assert!(next.stdout.contains("already landed"), "{}", next.output());
    assert!(
        !next.stdout.contains("work land w-012"),
        "{}",
        next.output()
    );
    drop_allow(&repo);
    let named = land_named(&repo, "w-012", &merge, "a-loosener");
    assert_eq!(named.code, 1, "{}", named.output());
}
