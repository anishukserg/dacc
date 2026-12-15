//! Ритуал решения 79 приземляет выдачу и перенос границы собственных коммитов работы
//! (работа w-grant-landed-by-work, ревью v-grant-landed-by-work, находка 7). Права
//! приземления читаются без выдач и переноса границы самой работы: их судит это же
//! приземление (`land_rights`: нужен loosen), и они не отказывают его как неприземлённые и
//! не служат правом исполнителю. Запись допуска, которой коснулась работа, читается в
//! состоянии до её первого такого коммита, граница — тоже. Выдача чужой работы в том же
//! диапазоне отказывает, как прежде.
#![expect(clippy::string_slice, reason = "LINT-DEBT: 4 места на 2026-12-15")]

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
    // Отказ называет причину: право выдал коммит самой работы.
    assert!(
        run.stdout.contains(&format!(
            "granted by commit {} of work w-010, and a grant of a work does not count for its own landing",
            &granted[..12]
        )),
        "{}",
        run.output()
    );
    assert_refused_untouched(&repo, &run, &before, &journal);

    let next = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &next, &granted, "w-010", &before, &journal);
}

/// Второй случай, где модель строже мира без работы (находка 18, после границы): W выдаёт a-boris
/// loosen, держатель снимает право работой w-014 и выдаёт снова работой w-013, и ритуал a-boris
/// отказан, хотя без коммита W он удался бы. Пара (профиль, право), которую выдала W, вычтена для
/// приземления W и после чужой повторной выдачи. Отказ говорит это: называет выдачу W, говорит, что
/// чужая выдача той же пары права не возвращает, и называет выход. Держатель приземляет ту же работу.
#[test]
fn a_regrant_by_another_work_does_not_restore_the_pair_the_work_granted_itself() {
    let repo = repo("ritual-regrant-after-work");
    let granted = grant(&repo, "w-012");
    work_support::assert_ok(&land_revocation_with_paths(
        &repo, "w-014", "a-boris", "loosen",
    ));
    work_support::assert_ok(&land_grant_with_paths(&repo, "w-013", "a-boris", "loosen"));
    allow_commit(&repo, "w-012");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_by(&repo, "w-012", "a-boris");
    assert_refused(&run, "loosen-denied");
    assert!(
        run.stdout.contains(&format!(
            "profile a-boris: the profile does not hold the loosen right: it is granted by commit {} of work w-012, and a grant of a work does not count for its own landing; the work itself granted this pair (profile, right), so a later grant of the same pair by another work does not restore it for this landing; the way out is a profile that holds the loosen right landing the work, or the work dropping its own grant of this pair",
            &granted[..12]
        )),
        "{}",
        run.output()
    );
    assert_refused_untouched(&repo, &run, &before, &journal);

    work_support::assert_ok(&done_by(&repo, "w-012", "a-loosener"));
}

/// Выход из отказа всегда называет держателя loosen, какое бы право ни было вычтено (находка 19).
/// Запись, которую создаёт W, — выдача, и приземлить работу с выдачей может только держатель loosen,
/// а не профиль с вычтенным правом: a-newbie по записи W получает landing, и ритуал отказан
/// `landing-denied`. Профиль с landing без loosen (a-boris) тоже отказан, приземляет только
/// держатель, и отказ называл бы его выходом даже для права landing.
#[test]
fn the_way_out_names_a_holder_of_loosen_for_a_withheld_landing_right() {
    let repo = repo("ritual-withheld-landing-right");
    repo.write(
        "doc/admission/a-newbie.rs",
        &recheck_support::profile("a-newbie", true, true),
    );
    commit_all(&repo, "[CHORE](cli): новый профиль", "w-012", true);
    allow_commit(&repo, "w-012");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_by(&repo, "w-012", "a-newbie");
    assert_refused(&run, "landing-denied");
    assert!(
        run.stdout
            .contains("the profile does not hold the landing right: it is granted by commit"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains(
            "the work itself granted this pair (profile, right), so a later grant of the same pair by another work does not restore it for this landing; the way out is a profile that holds the loosen right landing the work, or the work dropping its own grant of this pair"
        ),
        "{}",
        run.output()
    );
    assert!(
        !run.stdout
            .contains("a profile that holds the landing right"),
        "{}",
        run.output()
    );
    assert_refused_untouched(&repo, &run, &before, &journal);

    let plain = done_by(&repo, "w-012", "a-boris");
    assert_refused(&plain, "loosen-denied");
    assert_refused_untouched(&repo, &plain, &before, &journal);

    work_support::assert_ok(&done_by(&repo, "w-012", "a-loosener"));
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
    assert!(
        run.stdout
            .contains("a boundary move of work w-010 does not count for its own landing"),
        "{}",
        run.output()
    );
}

/// Перенос границы работы на ветви, а после него — перенос границы другой работы, приземлённый
/// держателем на основной: q одобрена границей основной, и без работы приземление проходит. С
/// работой оно отказано, и отказ называет настоящую причину: перенос самой работы (его коммит) и
/// значение границы до него, а не «границу, которую кто-то вернул назад»: назад никто не переносил.
#[test]
fn the_refusal_names_the_move_of_the_work_and_the_boundary_before_it() {
    let repo = repo("ritual-boundary-before-the-move");
    let fork = head(&repo);
    let q = grant(&repo, "w-015");
    let holder_move = commit_config(&repo, &boundary(&q), "w-016", true);
    work_support::assert_ok(&land_named(&repo, "w-016", &holder_move, "a-loosener"));
    let main = branch(&repo);
    repo.git(&["checkout", "-q", "-b", "side", &fork]);
    let own_move = commit_config(&repo, &boundary(&fork), "w-012", true);
    repo.git(&["checkout", "-q", &main]);
    repo.git(&[
        "merge",
        "-q",
        "--no-ff",
        "--no-verify",
        "-X",
        "ours",
        "-m",
        "[CHORE](cli): слияние\n\nDacc-Work: w-001",
        "side",
    ]);
    allow_commit(&repo, "w-012");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_by(&repo, "w-012", "a-boris");
    assert_unlanded(&repo, &run, &q, "w-015", &before, &journal);
    assert!(
        run.stdout
            .contains("a boundary move of work w-012 does not count for its own landing"),
        "{}",
        run.output()
    );
    // Перенос работы назван коммитом, и сказано, какое значение границы было до него.
    assert!(
        run.stdout
            .contains(&format!("move {}: none", &own_move[..12])),
        "{}",
        run.output()
    );
    // Значение в родителе приземления названо: до него одобряет граница основной ветви.
    assert!(
        run.stdout.contains(&format!("({})", &q[..12])),
        "{}",
        run.output()
    );
    assert!(
        !run.stdout.contains("moved back by anyone"),
        "{}",
        run.output()
    );
    assert_refused_untouched(&repo, &run, &before, &journal);
}
