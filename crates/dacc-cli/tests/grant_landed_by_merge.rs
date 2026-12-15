//! Слияние и выдача прав (работа w-grant-landed-by-work, ревью v-grant-landed-by-work).
//! Слияние вносит выдачу права или перенос границы, если его дерево шире опорного —
//! автоматического слияния родителей (работа w-merge-loosening): правка при разрешении слияния.
//! Такую выдачу одобряет приземление, которое названо её коммитом и судило её теми же ручками
//! (`loosening::commit_knobs`): право loosen обязательно, как у выдачи в обычном коммите. Слияние,
//! которое лишь объединяет выдачи сторон там, где git слил их сам, ничего не вносит: коммит
//! каждой стороны судится сам. Так же слияние судится по каждой прочей ручке: строка `dacc.allow`,
//! добавленная при разрешении, требует loosen у приземляющего, как у обычного коммита
//! (`merge_loosening` — прочие ручки и диапазонная проверка).
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 2 места на 2026-12-15")]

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

/// Слияние объединяет две приземлённые выдачи в разных записях: сторона основной ветви выдала
/// право landing профилю a-nolanding, сторона `side` — loosen профилю a-boris. Слияние чистое,
/// опорное дерево — автоматическое слияние родителей, и слияние ничего не вносит: до правки оно
/// отказывало `unlanded-grant`, а коммит каждой стороны судится сам.
#[test]
fn a_merge_that_only_unites_two_landed_grants_is_not_judged() {
    let repo = repo("grant-merge-union");
    let main = branch(&repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    grant_right(&repo, "w-013", "a-boris", "loosen");
    content(&repo, "w-013");
    repo.git(&["checkout", "-q", &main]);
    work_support::assert_ok(&land_grant_with_paths(
        &repo,
        "w-012",
        "a-nolanding",
        "landing",
    ));

    merge_unfinished(&repo);
    conclude_merge(&repo, "w-001");
    // Сторона приземлена после слияния: её коммит достижим из родителя приземления.
    work_support::assert_ok(&repo.tool_env(
        &["work", "done", "w-013", "-m", "[FEAT](cli): приземление"],
        &[("DACC_EXECUTOR", "a-loosener")],
    ));

    assert_lands(&loosen_done(&repo, "w-011", "a-boris"));
}

/// То же в одной записи: обе стороны правят строку прав профиля, git не сливает её сам (конфликт), и
/// слияние, объединившее права обеих сторон, шире каждой из них. Файл в конфликте сравнивается с
/// каждым родителем, и слияние судится: выдача слияния не в силе, пока её не приземлил держатель
/// loosen (отказ в закрытую сторону; прежде такое слияние ничего не вносило).
#[test]
fn a_merge_that_unites_two_grants_in_a_conflicting_record_is_judged() {
    let repo = repo("grant-merge-union-conflict");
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
    let merge = conclude_merge(&repo, "w-001");
    work_support::assert_ok(&repo.tool_env(
        &["work", "done", "w-013", "-m", "[FEAT](cli): приземление"],
        &[("DACC_EXECUTOR", "a-loosener")],
    ));

    let (before, journal) = (head(&repo), journal_at_head(&repo));
    let next = loosen_done(&repo, "w-011", "a-nolanding");
    assert_unlanded(&repo, &next, &merge, "w-001", &before, &journal);
    drop_allow(&repo);

    // Держатель приземляет слияние: выдача в силе.
    work_support::assert_ok(&land_named(&repo, "w-001", &merge, "a-loosener"));
    assert_lands(&loosen_done(&repo, "w-011", "a-nolanding"));
}

/// Диапазонная проверка сообщений судит слияние, которое выдаёт право сверх опорного дерева
/// (автоматического слияния родителей): без `Dacc-Loosen` — `loosening-unstated`, как у обычного
/// коммита.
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

/// Строка долга, которую слияние добавляет при разрешении.
const ALLOW: &str = "r-file-size\tsrc/big.rs\t600\tw-001\n";

/// Слияние, правка которого при разрешении добавила строку `dacc.allow`, приземляется, как коммит
/// с такой строкой: профиль с landing без loosen получает `loosen-denied`, и ручка названа. Прежде
/// ручки слияния были пусты, и приземление «слияния без ослабления» завершалось успехом.
#[test]
fn a_merge_that_adds_an_allow_line_is_not_landed_by_a_profile_without_loosen() {
    let repo = repo("allow-merge-denied");
    unfinished_merge(&repo);
    repo.write("dacc.allow", ALLOW);
    conclude_merge(&repo, "w-012");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = land_as(&repo, "w-012", "a-boris");
    assert_refused(&run, "loosen-denied");
    assert!(
        run.stdout.contains("dacc.allow entry added"),
        "{}",
        run.output()
    );
    assert_refused_untouched(&repo, &run, &before, &journal);
}

/// Держатель loosen приземляет такое слияние, названное работой.
#[test]
fn a_merge_that_adds_an_allow_line_is_landed_by_a_holder() {
    let repo = repo("allow-merge-landed");
    unfinished_merge(&repo);
    repo.write("dacc.allow", ALLOW);
    conclude_merge(&repo, "w-012");

    work_support::assert_ok(&land_as(&repo, "w-012", "a-loosener"));
}

/// Слияние внутри работы, которое добавило строку `dacc.allow`, — коммит работы: приземление работы
/// судит его теми же ручками и требует loosen, а слияние без правок ничего не требует.
#[test]
fn a_merge_inside_a_work_is_judged_for_an_allow_line() {
    for (edit, lander, refused) in [
        (true, "a-boris", true),
        (true, "a-loosener", false),
        (false, "a-boris", true),
    ] {
        let repo = repo(&format!("allow-merge-in-work-{edit}-{lander}"));
        let main = branch(&repo);
        repo.git(&["checkout", "-q", "-b", "side"]);
        repo.write("side.txt", "сторона\n");
        commit_all(&repo, "[CHORE](cli): сторона", "w-012", false);
        repo.git(&["checkout", "-q", &main]);
        repo.write("main.txt", "основная\n");
        commit_all(&repo, "[CHORE](cli): основная", "w-012", false);
        merge_unfinished(&repo);
        if edit {
            repo.write("dacc.allow", ALLOW);
        }
        let merge = conclude_merge(&repo, "w-012");
        // Строка работы вне слияния: приземляющему без loosen отказано и без слияния, поэтому
        // слияние без правок (последняя строка таблицы) судится по тому, что отказ не называет его.
        if !edit {
            allow_commit(&repo, "w-012");
        }
        let run = done_by(&repo, "w-012", lander);
        assert_eq!(run.code != 0, refused, "{}", run.output());
        if edit && refused {
            assert!(run.stdout.contains("loosen-denied"), "{}", run.output());
            assert!(
                run.stdout.contains("dacc.allow entry added"),
                "{}",
                run.output()
            );
        }
        if !edit {
            assert!(!run.output().contains(&merge[..12]), "{}", run.output());
        }
    }
}
