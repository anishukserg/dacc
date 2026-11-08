//! Ритуал решения 79 приземляет выдачу и перенос границы собственных коммитов работы
//! (работа w-grant-landed-by-work, ревью v-grant-landed-by-work, находка 7). Права
//! приземления читаются без выдач и переноса границы самой работы: их судит это же
//! приземление (`land_rights`: нужен loosen), и они не отказывают его как неприземлённые и
//! не служат правом исполнителю. Запись допуска, которой коснулась работа, читается в
//! состоянии до её первого такого коммита, граница — тоже. Выдача чужой работы в том же
//! диапазоне отказывает, как прежде.

mod common;
mod done_support;
mod grant_support;
mod independence_support;
mod recheck_support;
mod work_support;

use done_support::*;
use grant_support::*;
use independence_support::*;

/// Перенос границы собственным коммитом работы w-010 (Dacc-Loosen), затем содержимое: у
/// приземления без путей родитель уже несёт перенос неприземлённым. Выдача a-boris
/// чужой работы лежит раньше, и перенос ставит границу на неё.
fn mover_then_content(repo: &common::TempRepo) -> (String, String, String) {
    let granted = grant(repo, "w-012");
    let mover = commit_config(repo, &boundary(&granted), "w-010", true);
    let content = content(repo, "w-010");
    (granted, mover, content)
}

/// Держатель loosen приземляет ритуалом работу, в которой перенос границы: до правки отказ
/// `unlanded-grant` называл сам перенос работы, а совет называл ту самую команду, которая
/// отказала. Приземлённый перенос в силе: он одобряет выдачу a-boris, и a-boris приземляет
/// следующую работу.
#[test]
fn a_holder_lands_a_boundary_move_of_the_work_through_the_ritual() {
    let repo = repo("ritual-boundary-holder");
    let (_, _, content) = mover_then_content(&repo);

    work_support::assert_ok(&land(&repo, "w-010", &content));
    assert_lands(&loosen_done(&repo, "w-011", "a-boris"));
}

/// Держатель loosen выдаёт право собственному профилю в коммите работы и приземляет её
/// ритуалом: выдача в силе, и тот же профиль приземляет следующую работу. a-holder не держит
/// irreversible; право loosen у него было до работы.
#[test]
fn a_holder_who_grants_a_right_to_its_own_profile_lands_it_through_the_ritual() {
    let repo = repo("ritual-own-grant-holder");
    grant_right(&repo, "w-010", "a-holder", "irreversible");
    let content = content(&repo, "w-010");

    work_support::assert_ok(&land_by(&repo, "w-010", &content, "a-holder"));
    assert_lands(&loosen_done(&repo, "w-011", "a-holder"));
}

/// Нападение: a-boris (landing есть, loosen нет) выдаёт себе loosen ранним коммитом работы и
/// приземляет её ритуалом. Права приземления берут его запись в состоянии до выдачи, и выдача
/// не служит ему правом: приземление отказано, а выдача в силу не входит.
#[test]
fn a_profile_without_loosen_does_not_land_its_own_grant_through_the_ritual() {
    let repo = repo("ritual-own-grant-attack");
    let granted = grant(&repo, "w-010");
    let content = content(&repo, "w-010");
    review_of(&repo, "w-010", &content);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_by(&repo, "w-010", "a-boris");
    assert_refused(&run, "loosen-denied");
    assert!(
        run.stdout.contains("admission a-boris: loosen"),
        "{}",
        run.output()
    );
    assert_refused_untouched(&repo, &run, &before, &journal);

    let next = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &next, &granted, "w-010", &before, &journal);
}

/// Перенос границы в работе, которую приземляет профиль без loosen, отказан: ручку судит
/// приземление, и права читаются до работы.
#[test]
fn a_profile_without_loosen_does_not_land_a_boundary_move_through_the_ritual() {
    let repo = repo("ritual-boundary-plain");
    let (_, _, content) = mover_then_content(&repo);

    let run = land_by(&repo, "w-010", &content, "a-plain");
    assert_refused(&run, "loosen-denied");
    assert!(
        run.stdout.contains("admission_approved_through moved"),
        "{}",
        run.output()
    );
}

/// Неприземлённый перенос границы чужой работы в том же диапазоне, между коммитами работы,
/// отказывает приземление по-прежнему: пропускаются коммиты самой работы, не все.
#[test]
fn a_boundary_move_of_another_work_in_the_same_range_still_refuses() {
    let repo = repo("ritual-other-work-in-range");
    let granted = grant(&repo, "w-010");
    let other = commit_config(&repo, &boundary(&granted), "w-012", true);
    let content = content(&repo, "w-010");
    review_of(&repo, "w-010", &content);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_by(&repo, "w-010", "a-loosener");
    assert_unlanded(&repo, &run, &other, "w-012", &before, &journal);
}

/// Перенос границы самой работы не одобряет выдачу, на которую опираются права исполнителя:
/// граница читается до работы. a-holder держит loosen, но не irreversible; чужая работа выдала
/// ему irreversible, и никто её не приземлил. Работа w-010 ставит границу на эту выдачу и
/// приземляется ритуалом тем же профилем: он не получает права от переноса, который сам
/// приземляет.
#[test]
fn a_boundary_move_of_the_work_does_not_approve_a_grant_of_the_lander() {
    let repo = repo("ritual-boundary-own-grant");
    let granted = grant_right(&repo, "w-012", "a-holder", "irreversible");
    commit_config(&repo, &boundary(&granted), "w-010", true);
    let content = content(&repo, "w-010");
    review_of(&repo, "w-010", &content);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_by(&repo, "w-010", "a-holder");
    assert_unlanded(&repo, &run, &granted, "w-012", &before, &journal);
}

/// Снятое право не воскресает. a-boris получил loosen приземлённой работой; работа w-012
/// выдала другому профилю право и тронула запись a-boris комментарием; держатель потом снял
/// у a-boris loosen. Ритуал читает права в родителе приземления и до коммитов работы, и право
/// должно быть в обоих: снятое после начала работы не действует. До правки запись a-boris
/// читалась в состоянии до работы, и снявшийся профиль приземлял ослабление храповика.
#[test]
fn a_right_revoked_after_the_work_began_is_not_resurrected_by_the_ritual() {
    let repo = repo("ritual-revoked");
    work_support::assert_ok(&land_grant_with_paths(&repo, "w-013", "a-boris", "loosen"));
    grant_and_touch(&repo, "w-012");
    work_support::assert_ok(&land_revocation_with_paths(
        &repo, "w-014", "a-boris", "loosen",
    ));
    // Контроль: снятие действует для обычного приземления.
    assert_refused(&loosen_done(&repo, "w-011", "a-boris"), "loosen-denied");
    drop_allow(&repo);
    allow_commit(&repo, "w-012");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_by(&repo, "w-012", "a-boris");
    assert_refused(&run, "loosen-denied");
    assert_refused_untouched(&repo, &run, &before, &journal);
}

/// То же по желанию, без предвидения: после снятия права ветка отводится от коммита до снятия,
/// там делается коммит работы, ветка вливается. Запись в родителе приземления несёт
/// `loosen: false`, а в состоянии до коммита работы право есть.
#[test]
fn a_right_revoked_before_a_merge_of_the_work_is_not_resurrected_by_the_ritual() {
    let repo = repo("ritual-revoked-branch");
    work_support::assert_ok(&land_grant_with_paths(&repo, "w-013", "a-boris", "loosen"));
    let before_revocation = head(&repo);
    work_support::assert_ok(&land_revocation_with_paths(
        &repo, "w-014", "a-boris", "loosen",
    ));
    let main = branch(&repo);
    repo.git(&["checkout", "-q", "-b", "side", &before_revocation]);
    grant_and_touch(&repo, "w-012");
    allow_commit(&repo, "w-012");
    repo.git(&["checkout", "-q", &main]);
    repo.git(&[
        "merge",
        "-q",
        "--no-ff",
        "--no-verify",
        "-m",
        "[CHORE](cli): слияние стороны\n\nDacc-Work: w-001",
        "side",
    ]);
    let record = std::fs::read_to_string(repo.path("doc/admission/a-boris.rs")).expect("запись");
    assert!(record.contains("loosen: false"), "контроль: {record}");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_by(&repo, "w-012", "a-boris");
    assert_refused(&run, "loosen-denied");
    assert_refused_untouched(&repo, &run, &before, &journal);
}

/// Выдача q профилю a-boris не приземлена; держатель вводит границу на q и приземляет перенос
/// по имени (q одобрена). Работа w-012 переносит границу вперёд, затем кто-то возвращает её
/// к основе: перенос назад — ужесточение, и q больше не одобрена. Ритуал не читает прежнюю,
/// более широкую границу: коммит одобрен для приземления, только если он предок и границы до
/// работы, и границы родителя приземления.
#[test]
fn a_boundary_moved_back_after_the_work_began_is_not_resurrected_by_the_ritual() {
    let repo = repo("ritual-boundary-back");
    let base = head(&repo);
    let granted = grant(&repo, "w-013");
    let mover = commit_config(&repo, &boundary(&granted), "w-014", true);
    work_support::assert_ok(&land_named(&repo, "w-014", &mover, "a-loosener"));
    let forward = head(&repo);
    commit_config(&repo, &boundary(&forward), "w-012", true);
    commit_config(&repo, &boundary(&base), "w-012", false);
    let (before, journal) = (head(&repo), journal_at_head(&repo));
    // Контроль: граница снова не одобряет q для обычного приземления.
    let control = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &control, &granted, "w-013", &before, &journal);
    drop_allow(&repo);
    allow_commit(&repo, "w-012");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_by(&repo, "w-012", "a-boris");
    assert_unlanded(&repo, &run, &granted, "w-013", &before, &journal);
}

/// То же по желанию: ветка отводится от коммита до ужесточения границы, там работа переносит
/// границу вперёд, ветка вливается (конфликт строки границы разрешён значением основной
/// ветви, к основе).
#[test]
fn a_boundary_tightened_before_a_merge_of_the_work_is_not_resurrected_by_the_ritual() {
    let repo = repo("ritual-boundary-branch");
    let base = head(&repo);
    let granted = grant(&repo, "w-013");
    let mover = commit_config(&repo, &boundary(&granted), "w-014", true);
    work_support::assert_ok(&land_named(&repo, "w-014", &mover, "a-loosener"));
    let before_tightening = head(&repo);
    commit_config(&repo, &boundary(&base), "w-001", false);
    let main = branch(&repo);
    repo.git(&["checkout", "-q", "-b", "side", &before_tightening]);
    commit_config(&repo, &boundary(&before_tightening), "w-012", true);
    allow_commit(&repo, "w-012");
    repo.git(&["checkout", "-q", &main]);
    let merged = repo.git_code(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    assert_eq!(merged, 1, "контроль: строка границы в конфликте");
    repo.write("dacc.toml", &boundary(&base));
    conclude_merge(&repo, "w-001");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_by(&repo, "w-012", "a-boris");
    assert_unlanded(&repo, &run, &granted, "w-013", &before, &journal);
}
