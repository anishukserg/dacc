//! Перенос границы одобренных выдач после коммита с настройкой, которую нынешний разбор
//! не принимает (работа w-grant-landed-by-work, ревью v-grant-landed-by-work, находка 5).
//! Прежняя сторона перехода, которую не разобрать, читается как «ключей нет», и перенос
//! границы на значение — ручка, как без неё; новая сторона, которую не разобрать, ключа не
//! задаёт, и ручку даёт следующий читаемый коммит. Иначе два коммита вели бы границу мимо
//! приземления и одобряли бы все выдачи до неё. Записи допуска читаются тем же снисходительным
//! правилом: запись, в которой права не прочесть, прав не выдаёт.

mod common;
mod done_support;
mod grant_support;
mod independence_support;
mod recheck_support;
mod work_support;

use common::TempRepo;
use done_support::*;
use grant_support::*;

/// Настройка, которую нынешний разбор не принимает: ключ переименован.
const BROKEN: &str = "doctest_floor = \"0\"\nwip_limit = \"1\"\n";

/// Коммит `dacc.toml` с текстом `text` мимо хука (хук отказал бы нечитаемой настройке).
fn commit_config(repo: &TempRepo, text: &str, work: &str) -> String {
    repo.write("dacc.toml", text);
    repo.git(&["add", "--", "dacc.toml"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): настройка",
        "-m",
        &format!("Dacc-Work: {work}"),
    ]);
    head(repo)
}

/// Настройка, которая вводит границу на коммит `grant`.
fn boundary(grant: &str) -> String {
    format!("doctest_floor = \"0\"\nadmission_approved_through = \"{grant}\"\n")
}

/// Перенос границы называет коммит, а не выдачу: отказ `unlanded-grant` про ручку границы.
fn assert_boundary_unlanded(repo: &TempRepo, run: &common::Run, mover: &str, before: &str) {
    let journal = journal_at_head(repo);
    assert_unlanded(repo, run, mover, "w-012", before, &journal);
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
    commit_config(&repo, BROKEN, "w-012");
    let mover = commit_config(&repo, &boundary(&granted), "w-012");
    let before = head(&repo);

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_boundary_unlanded(&repo, &run, &mover, &before);
}

/// Контроль: без коммита с нечитаемой настройкой тот же перенос границы отказан.
#[test]
fn a_boundary_move_without_the_unreadable_commit_is_refused() {
    let repo = repo("grant-boundary-readable-parent");
    let granted = grant(&repo, "w-012");
    let mover = commit_config(&repo, &boundary(&granted), "w-012");
    let before = head(&repo);

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_boundary_unlanded(&repo, &run, &mover, &before);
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
    );
    let repair = commit_config(&repo, &boundary(&granted), "w-012");
    assert_ne!(broken, repair);
    let before = head(&repo);

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_boundary_unlanded(&repo, &run, &repair, &before);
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
