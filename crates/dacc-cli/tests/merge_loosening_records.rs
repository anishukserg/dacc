//! Ручка заявки и нечитаемая настройка родителя у слияния (работа w-merge-loosening, находка 3
//! ревью v-merge-loosening): исход работы обещает тест на слияние, возвращающее прежнее значение любой
//! ручки перечня, а заявки `intake!` (продление срока, удаление открытой заявки) и настройки
//! родителя, которую разбор не принимает, среди тестов слияния не было, и мутация «`Scope::All` без
//! заявок» их все переживала. Здесь: слияние, разрешённое в сторону, ответвлённую до сокращения
//! срока, и слияние, удалившее открытую заявку, судятся как обычный коммит; слияние без правки — нет;
//! слияние, починившее настройку, которую не прочесть, требует причины.
#![expect(
    clippy::needless_pass_by_value,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 3 места на 2026-12-15")]

mod common;

#[path = "support/loosening.rs"]
mod loosening;
#[path = "support/merge.rs"]
mod merge;
use loosening::{base, HEADER};
use merge::*;

const INTAKE: &str = "doc/intake/i-ask.rs";

fn rules() -> String {
    format!("{HEADER}r-file-size\tfile-lines\tlimit=500,test_limit=500\n")
}

/// Запись открытой заявки со сроком в `day` октября 2026.
fn intake(day: u32) -> String {
    format!(
        "dacc_work::intake!(\"i-ask\",\n    title: NonEmptyStr::new(\"Нужен экспорт\"),\n    kind: IntakeKind::Request,\n    source: NonEmptyStr::new(\"пилот\"),\n    owner: crate::admission::a_maintainer,\n    opened: date!(2026, 9, 1),\n    due: dacc_core::date!(2026, 10, {day}),\n    outcome: IntakeOutcome::Open,\n);\n"
    )
}

/// Что слияние делает с записью заявки при разрешении.
enum Resolve {
    /// Ничего: автоматическое слияние берёт запись основной.
    Nothing,
    /// Берёт запись стороны, ответвлённой до сокращения срока.
    Side,
    /// Удаляет запись.
    Remove,
}

/// Основная сокращает срок заявки с 30 до 15 октября, сторона, ответвлённая до этого, добавляет
/// файл; слияние стороны в основную разрешает запись как `resolve`. Возвращает основу диапазона.
fn merged(name: &str, resolve: Resolve) -> (common::TempRepo, String) {
    let repo = base(name, &rules());
    repo.write(INTAKE, &intake(30));
    commit(&repo, "[CHORE](cli): заявка", REASON);
    let start = head(&repo);
    let main = branch(&repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    repo.write("side.txt", "сторона\n");
    commit(&repo, "[CHORE](cli): сторона", "");
    repo.git(&["checkout", "-q", &main]);
    repo.write(INTAKE, &intake(15));
    commit(&repo, "[CHORE](cli): срок короче", "");
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    match resolve {
        Resolve::Nothing => {}
        Resolve::Side => {
            repo.git(&["checkout", "side", "--", INTAKE]);
        }
        Resolve::Remove => {
            repo.git(&["rm", "-q", INTAKE]);
        }
    }
    conclude(&repo, "");
    (repo, start)
}

/// Слияние, которое вернуло срок стороны (30 октября вместо 15), продлило срок: ручка заявки, как у
/// обычного коммита. С причиной принято.
#[test]
fn a_merge_that_brings_back_a_longer_due_is_judged() {
    let (repo, start) = merged("mlr-due", Resolve::Side);
    let run = range(&repo, &start);
    assert_unstated(&run, "intake i-ask: due extended (2026-10-15 → 2026-10-30)");
    state_reason(&repo);
    let run = range(&repo, &start);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Слияние, которое удалило открытую заявку: ручка заявки.
#[test]
fn a_merge_that_removes_an_open_intake_is_judged() {
    let (repo, start) = merged("mlr-removed", Resolve::Remove);
    let run = range(&repo, &start);
    assert_unstated(&run, "intake i-ask: removed while open");
    state_reason(&repo);
    let run = range(&repo, &start);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Контроль: слияние без правки при разрешении заявку не трогает, срок основной остаётся.
#[test]
fn a_merge_that_keeps_the_shorter_due_is_not_judged() {
    let (repo, start) = merged("mlr-clean", Resolve::Nothing);
    let run = range(&repo, &start);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Сторона вносит в `dacc.toml` ключ прежнего выпуска, который нынешний разбор не принимает
/// (`wip_limit`), мимо хука; основная правит другой файл. Автоматическое слияние берёт `dacc.toml`
/// стороны, и слияние, которое настройку чинит, меняет то, чего не прочесть: ручка «настройка
/// родителя не разбирается», как у обычного коммита. Диапазон начинается с коммита стороны, и его
/// собственный разбор настройки не судится.
#[test]
fn a_merge_that_repairs_an_unreadable_setting_is_judged() {
    let repo = base("mlr-unread", &rules());
    let main = branch(&repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    repo.write("dacc.toml", "doctest_floor = \"47\"\nwip_limit = \"1\"\n");
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): настройка",
        "-m",
        "Dacc-Work: w-dec",
    ]);
    let start = head(&repo);
    repo.git(&["checkout", "-q", &main]);
    repo.write("main.txt", "основная\n");
    commit(&repo, "[CHORE](cli): основная", "");
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    repo.write("dacc.toml", "doctest_floor = \"47\"\n");
    conclude(&repo, "");

    let run = range(&repo, &start);
    assert_unstated(&run, "settings at the parent are not read (dacc.toml)");
    state_reason(&repo);
    let run = range(&repo, &start);
    assert_eq!(run.code, 0, "{}", run.output());
}
