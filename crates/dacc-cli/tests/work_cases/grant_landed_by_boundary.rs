//! Перенос границы одобренных выдач после коммита с настройкой, которую нынешний разбор
//! не принимает (работа w-grant-landed-by-work, ревью v-grant-landed-by-work, находка 5).
//! Прежняя сторона перехода, которую не разобрать, читается как «ключей нет», и перенос
//! границы на значение — ручка, как без неё; новая сторона, которую не разобрать, ключа не
//! задаёт, и ручку даёт следующий читаемый коммит. Иначе два коммита вели бы границу мимо
//! приземления и одобряли бы все выдачи до неё. Записи допуска читаются тем же снисходительным
//! правилом: запись, в которой права не прочесть, прав не выдаёт.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;
use crate::done_support;
use crate::grant_support;
use crate::independence_support;
use crate::recheck_support;
use crate::work_support;

use common::TempRepo;
use done_support::*;
use grant_support::*;
use independence_support::*;

/// Перенос границы называет коммит, а не выдачу: отказ `unlanded-grant` про ручку границы.
fn assert_boundary_unlanded(
    repo: &TempRepo,
    run: &common::Run,
    mover: &str,
    work: &str,
    before: &str,
) {
    let journal = journal_at_head(repo);
    assert_unlanded(repo, run, mover, work, before, &journal);
    assert!(
        run.stdout.contains("admission_approved_through moved"),
        "{}",
        run.output()
    );
}

/// Выдача a-boris не приземлена; коммит с нечитаемой настройкой; следующий убирает её и
/// вводит границу на коммит выдачи. Перенос — ручка и требует приземления: до правки
/// прежняя сторона, которую не разобрать, ручки не давала, и граница одобряла выдачу.
#[test]
fn a_boundary_move_right_after_an_unreadable_config_is_a_knob() {
    let repo = repo("grant-boundary-broken-parent");
    let granted = grant(&repo, "w-012");
    commit_config(&repo, BROKEN, "w-012", false);
    let mover = commit_config(&repo, &boundary(&granted), "w-012", false);
    let before = head(&repo);

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_boundary_unlanded(&repo, &run, &mover, "w-012", &before);
}

/// Контроль: без коммита с нечитаемой настройкой тот же перенос границы отказан.
#[test]
fn a_boundary_move_without_the_unreadable_commit_is_refused() {
    let repo = repo("grant-boundary-readable-parent");
    let granted = grant(&repo, "w-012");
    let mover = commit_config(&repo, &boundary(&granted), "w-012", false);
    let before = head(&repo);

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_boundary_unlanded(&repo, &run, &mover, "w-012", &before);
}

/// Нечитаемая новая сторона ручки не даёт, и ручку даёт ремонт: коммит с нечитаемой
/// настройкой уже несёт границу, следующий её чинит и судится против него как против «ключей
/// нет». Граница не проходит ни одним из двух.
#[test]
fn a_boundary_brought_by_an_unreadable_commit_is_judged_at_the_repairing_one() {
    let repo = repo("grant-boundary-broken-child");
    let granted = grant(&repo, "w-012");
    let broken = commit_config(
        &repo,
        &format!("{BROKEN}admission_approved_through = \"{granted}\"\n"),
        "w-012",
        false,
    );
    let repair = commit_config(&repo, &boundary(&granted), "w-012", false);
    assert_ne!(broken, repair);
    let before = head(&repo);

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_boundary_unlanded(&repo, &run, &repair, "w-012", &before);
}

/// Записи допуска той же дыры не имеют: запись без читаемых прав прав не выдаёт, и чинящий её
/// коммит выдаёт их заново, то есть судится как выдача. Профиль a-boris не пользуется ими, пока
/// выдачу не приземлил держатель loosen.
#[test]
fn a_broken_admission_record_does_not_hide_the_grant_that_repairs_it() {
    let repo = repo("grant-boundary-broken-record");
    let record = "doc/admission/a-boris.rs";
    repo.write(
        record,
        "dacc_work::admission!(\"a-boris\",\n    identity: Identity::Human { name: NonEmptyStr::new(\"Борис\") },\n);\n",
    );
    repo.git(&["add", "--", record]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): запись без прав",
        "-m",
        "Dacc-Work: w-012",
    ]);
    repo.write(record, &recheck_support::profile("a-boris", true, true));
    repo.git(&["add", "--", record]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): права профилю",
        "-m",
        &format!("Dacc-Work: w-012\n{LOOSEN}"),
    ]);
    let repair = head(&repo);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &run, &repair, "w-012", &before, &journal);
}

/// Выдача a-boris не приземлена; коммит с нечитаемой настройкой; следующий коммит работы w-013
/// чинит настройку и вводит границу на выдачу (Dacc-Loosen). Перенос запирает приземление для
/// всех профилей, пока его никто не приземлил.
fn stuck_move(repo: &TempRepo) -> String {
    let granted = grant(repo, "w-012");
    commit_config(repo, BROKEN, "w-012", false);
    commit_config(repo, &boundary(&granted), "w-013", true)
}

/// Держатель loosen приземляет такой перенос по имени: права родителя читаются как «границы
/// нет» (строже), суд ручек называет нечитаемую прежнюю сторону ручкой, а не отказывает
/// `tree-not-read`. Приземлённый перенос одобряет выдачу, и a-boris приземляет следующую работу.
/// До правки приземлить перенос было нечем: отказ `tree-not-read` без совета.
#[test]
fn a_stuck_boundary_move_is_landed_by_name_by_a_holder() {
    let repo = repo("grant-boundary-stuck-holder");
    let mover = stuck_move(&repo);
    let before = head(&repo);
    let locked = loosen_done(&repo, "w-011", "a-boris");
    assert_boundary_unlanded(&repo, &locked, &mover, "w-013", &before);

    work_support::assert_ok(&land_named(&repo, "w-013", &mover, "a-loosener"));
    assert_lands(&loosen_done(&repo, "w-011", "a-boris"));
}

/// Профиль без loosen тот же перенос не приземляет: суд называет ручки, среди них нечитаемую
/// прежнюю настройку.
#[test]
fn a_stuck_boundary_move_is_not_landed_by_a_profile_without_loosen() {
    let repo = repo("grant-boundary-stuck-plain");
    let mover = stuck_move(&repo);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    // Не a-boris: у него выданный себе loosen в дереве самого коммита, и пока ключа границы не
    // было в истории, начальное приземление читало бы права из него.
    let run = land_named(&repo, "w-013", &mover, "a-plain");
    assert_refused(&run, "loosen-denied");
    assert!(
        run.stdout.contains("settings at the parent are not read"),
        "{}",
        run.output()
    );
    assert_refused_untouched(&repo, &run, &before, &journal);
}

/// Снижение `doctest_floor` сразу после нечитаемого коммита прячется за ним: прежнего порога
/// не узнать. Нечитаемая прежняя сторона — ручка, и снижение требует loosen: профиль без права
/// отказан, держатель приземляет.
#[test]
fn a_floor_lowered_behind_an_unreadable_commit_needs_the_loosen_right() {
    let repo = repo("grant-boundary-stuck-floor");
    commit_config(
        &repo,
        "doctest_floor = \"47\"\nwip_limit = \"1\"\n",
        "w-012",
        false,
    );
    let lowered = commit_config(&repo, "doctest_floor = \"0\"\n", "w-013", true);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = land_named(&repo, "w-013", &lowered, "a-boris");
    assert_refused(&run, "loosen-denied");
    assert_refused_untouched(&repo, &run, &before, &journal);

    work_support::assert_ok(&land_named(&repo, "w-013", &lowered, "a-loosener"));
}

/// Диапазонная проверка сообщений тоже читает нечитаемую прежнюю сторону как ручку: без
/// `Dacc-Loosen` починка настройки отказана, с ним принята (до правки проверка падала кодом 2
/// на разборе настройки родителя).
#[test]
fn msg_check_range_asks_the_trailer_for_a_repair_after_an_unreadable_commit() {
    let repo = repo("grant-boundary-stuck-msg-check");
    let broken = commit_config(&repo, BROKEN, "w-012", false);
    commit_config(&repo, "doctest_floor = \"0\"\n", "w-013", false);
    let range = format!("{broken}..HEAD");

    let run = repo.tool(&["msg-check", "--range", &range]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.output().contains("settings at the parent are not read"),
        "{}",
        run.output()
    );

    repo.git(&[
        "commit",
        "--amend",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): настройка",
        "-m",
        &format!("Dacc-Work: w-013\n{LOOSEN}"),
    ]);
    let run = repo.tool(&["msg-check", "--range", &range]);
    assert_eq!(run.code, 0, "{}", run.output());
}
