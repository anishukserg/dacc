//! Выдача прав, приземлённая работой (работа w-grant-landed-by-work, решение 79).
//! Ритуал «содержимое закоммичено, ревью называет его, `work done` без путей»
//! кладёт выдачу права в более ранний коммит работы, а приземление — позднее
//! событие `commit = "self"` в коммите одного журнала. Выдача в силе, если её
//! коммит приземлён: назван событием landed, внёс приземление `self` либо
//! принадлежит работе, приземлённой так (трейлер `Dacc-Work`, достижим из родителя
//! приземления). Права профиля — права дерева до коммита плюс приземлённые выдачи
//! (`unlanded-grant`).
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(unused_qualifications, reason = "LINT-DEBT: 1 место на 2026-12-15")]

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
use recheck_support::*;

/// Выдача в коммите работы, приземлённой `work done` без путей, в силе: профиль,
/// получивший право, приземляет следующую работу, и пересмотр приземлений (pre-push,
/// CI) судит её так же. До правки следующее приземление отказывало `unlanded-grant`
/// навсегда: событие называет `self`, а не коммит выдачи.
#[test]
fn a_grant_in_a_commit_of_a_work_landed_without_paths_is_in_force() {
    let repo = repo("grant-work-in-force");
    let base = head(&repo);
    grant(&repo, "w-010");
    let content = content(&repo, "w-010");
    work_support::assert_ok(&land(&repo, "w-010", &content));
    assert_eq!(
        repo.git(&["diff", "--name-only", "HEAD^", "HEAD"]).trim(),
        "doc/journal.toml",
        "приземление без путей несёт один журнал"
    );
    assert!(journal_at_head(&repo).contains("commit = \"self\""));

    assert_lands(&loosen_done(&repo, "w-011", "a-boris"));
    assert_passes(&repo.tool(&["gate", "--journal-only", "--base", &base, "--at", "HEAD"]));
}

/// Выдача, которую не приземлил никто, остаётся без силы: работа приземлена, но
/// выдающий коммит лежит после приземления и из родителя приземления недостижим.
#[test]
fn a_grant_committed_after_the_landing_of_its_work_stays_unlanded() {
    let repo = repo("grant-work-after-landing");
    let content = content(&repo, "w-010");
    work_support::assert_ok(&land(&repo, "w-010", &content));
    let late = grant(&repo, "w-010");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &run, &late, "w-010", &before, &journal);
}

/// Выдача работы, которую никто не приземлял, остаётся без силы, а приземление
/// другой работы её не одобряет.
#[test]
fn a_grant_of_a_work_that_nobody_landed_stays_unlanded() {
    let repo = repo("grant-work-never");
    let granted = grant(&repo, "w-010");
    content(&repo, "w-010");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &run, &granted, "w-010", &before, &journal);
}

/// Приземлена работа с другим трейлером: выдача коммитом работы w-012 не её коммит,
/// и приземление w-010 её не одобряет.
#[test]
fn a_grant_of_another_work_is_not_landed_by_a_landed_work() {
    let repo = repo("grant-work-other");
    let other = grant(&repo, "w-012");
    let content = content(&repo, "w-010");
    work_support::assert_ok(&land(&repo, "w-010", &content));
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &run, &other, "w-012", &before, &journal);
}

/// Приземление, восстановленное из истории, права не судило: оно покрывает коммит, который
/// называет, но не остальные коммиты своей работы.
#[test]
fn a_landing_restored_from_history_covers_only_the_commit_it_names() {
    let repo = repo("grant-work-history");
    let granted = grant(&repo, "w-010");
    let named = content(&repo, "w-010");
    let tree = tree_of(&repo, "HEAD");
    forge(
        &repo,
        &format!(
            "[[events]]\nevent = \"landed\"\nwork = \"w-010\"\n{AT}\ncommit = \"{named}\"\ntree = \"{tree}\"\nevidence = \"history\"\n"
        ),
    );
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[PLAN](cli): журнал",
        "-m",
        "Dacc-Work: w-001",
    ]);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &run, &granted, "w-010", &before, &journal);
}

/// Слияние, в котором появилось право против каждого из родителей (правка при
/// разрешении слияния), судится: его никто не приземлял. До правки `git log
/// --no-merges` слияние пропускал.
#[test]
fn a_merge_that_widens_rights_against_each_parent_is_judged() {
    let repo = repo("grant-work-merge-widens");
    diverge(&repo, |repo| {
        repo.write("side.txt", "сторона\n");
        repo.commit_work("[CHORE](cli): сторона", "w-001");
    });
    merge_unfinished(&repo);
    widen(&repo);
    let merge = conclude_merge(&repo, "w-010");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &run, &merge, "w-010", &before, &journal);
}

/// Слияние, которое лишь наследует приземлённую выдачу стороны, не судится: оно
/// расходится с первым родителем, но равно второму. Выдача приземлена `work done`
/// с путём записи в самом коммите стороны; слияние попадает в историю записи
/// (контроль), и приземление следующей работы проходит.
#[test]
fn a_merge_that_only_inherits_a_landed_grant_is_not_judged() {
    let repo = repo("grant-work-merge-inherits");
    diverge(&repo, |repo| {
        work_support::assert_ok(&land_grant_with_paths(repo, "w-012", "a-boris", "loosen"));
    });
    repo.git(&[
        "merge",
        "-q",
        "--no-ff",
        "--no-verify",
        "-m",
        "[CHORE](cli): слияние стороны\n\nDacc-Work: w-001",
        "side",
    ]);
    let merge = head(&repo);
    let history = repo.git(&[
        "log",
        "--full-history",
        "--format=%H",
        "--",
        "doc/admission/",
    ]);
    assert!(
        history.lines().any(|line| line == merge),
        "контроль: {history}"
    );

    assert_lands(&loosen_done(&repo, "w-011", "a-boris"));
}

/// Драйвер textconv на `*.toml` сводит каждую версию журнала к одной строке, и
/// патч `git show` пустеет. Приземление `self`, внёсшее выдачу, читается без textconv.
fn textconv_toml(repo: &TempRepo) {
    let script = repo.outside("textconv.sh", "#!/bin/sh\necho converted\n");
    let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    std::fs::set_permissions(&script, mode).expect("права");
    repo.write(".git/info/attributes", "*.toml diff=tx\n");
    repo.git(&["config", "diff.tx.textconv", script.to_str().expect("путь")]);
}

/// Выдача приземлена в собственном коммите приземления (`work done` с путём записи),
/// драйвер textconv прячет патч журнала: приземление `self` всё равно находится.
#[test]
fn a_textconv_driver_does_not_hide_the_self_landing_of_a_grant() {
    let repo = repo("grant-work-textconv");
    work_support::assert_ok(&land_grant_with_paths(&repo, "w-012", "a-boris", "loosen"));
    textconv_toml(&repo);
    // Контроль: драйвер сводит обе версии журнала к одной строке, и патч пуст.
    let patch = ["show", "--format=", "-U0", "HEAD", "--", "doc/journal.toml"];
    assert!(repo.git(&patch).trim().is_empty(), "драйвер не прячет патч");
    let mut raw = patch.to_vec();
    raw.insert(1, "--no-textconv");
    assert!(repo.git(&raw).contains("+commit = \"self\""));

    assert_lands(&loosen_done(&repo, "w-011", "a-boris"));
}

/// Событие прежней формы: хэш коммита и исполнитель a-boris без права loosen — так 1.0
/// приземляла `work land`, не судя более ранние коммиты работы. Оно покрывает названный
/// коммит, но не выдачу себе права в более раннем коммите той же работы: исполнитель не
/// держит loosen в правах родителя приземления.
#[test]
fn a_landing_of_the_1_0_shape_by_a_profile_without_loosen_covers_only_its_commit() {
    let repo = repo("grant-work-1-0-shape");
    let granted = grant(&repo, "w-012");
    let named = content(&repo, "w-012");
    let tree = tree_of(&repo, "HEAD");
    forge(
        &repo,
        &events("w-012", "a-boris", &named, &tree, Some("a-boris")),
    );
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[PLAN](cli): журнал",
        "-m",
        "Dacc-Work: w-001",
    ]);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &run, &granted, "w-012", &before, &journal);
}

/// Начальное приземление `self` (пометка bootstrap) судит ослабление одного приземляемого
/// коммита, а не коммиты работы: исполнитель держит loosen, но пометка оставляет покрытие
/// одним названным коммитом.
#[test]
fn a_bootstrap_self_landing_does_not_cover_earlier_commits_of_its_work() {
    let repo = repo("grant-work-bootstrap");
    let granted = grant(&repo, "w-012");
    content(&repo, "w-012");
    forge_self_landing(&repo, "w-012", Some("a-loosener"), true);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &run, &granted, "w-012", &before, &journal);
}

/// Приземление `self` прежней формы без исполнителя не судило право: оно не покрывает
/// ранние коммиты работы.
#[test]
fn a_self_landing_without_an_executor_does_not_cover_earlier_commits_of_its_work() {
    let repo = repo("grant-work-no-executor");
    let granted = grant(&repo, "w-012");
    content(&repo, "w-012");
    forge_self_landing(&repo, "w-012", None, false);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &run, &granted, "w-012", &before, &journal);
}

/// `work land` называет коммит хэшем, и держатель loosen судит все коммиты работы
/// (`land_rights`): выдача в более раннем коммите работы в силе.
#[test]
fn a_hash_landing_by_a_holder_covers_earlier_commits_of_its_work() {
    let repo = repo("grant-work-hash-holder");
    grant(&repo, "w-012");
    content(&repo, "w-012");
    work_support::assert_ok(&land_as(&repo, "w-012", "a-loosener"));
    assert!(!journal_at_head(&repo).contains("commit = \"self\""));

    assert_lands(&loosen_done(&repo, "w-011", "a-boris"));
}

/// Выдача в записи без пробела `loosen:true` — ручка выдачи, и в силе она так же, как та же
/// выдача с пробелом: право и ручка читаются одним разбором. До правки ручка читала запись без
/// пробелов, а право в силе — только точный текст `loosen: true`, и одобренная держателем
/// выдача оставалась без силы.
#[test]
fn a_grant_written_without_a_space_is_in_force_once_a_holder_landed_it() {
    let repo = repo("grant-work-no-space");
    replace_in(&repo, ADMISSION, "loosen: false", "loosen:true");
    work_support::assert_ok(&land_record(&repo, "w-013", ADMISSION));

    assert_lands(&loosen_done(&repo, "w-011", "a-boris"));
}

/// Право, записанное сырым идентификатором `r#loosen: true`, для компилятора то же поле `loosen`, и
/// реестр держит право. Инструмент читает его так же: выдача, которую приземлил держатель, в силе.
/// До правки разбор прав сравнивал часть поля с `loosen:true` целиком и терял приставку `r#`:
/// запись приземлялась без ручки, а следующее ослабление a-boris отказывало `loosen-denied`
/// (находка 17 ревью v-grant-landed-by-work).
#[test]
fn a_grant_written_as_a_raw_identifier_is_in_force_once_a_holder_landed_it() {
    let repo = repo("grant-work-raw-ident");
    replace_in(&repo, ADMISSION, "loosen: false", "r#loosen: true");
    work_support::assert_ok(&land_record(&repo, "w-013", ADMISSION));

    assert_lands(&loosen_done(&repo, "w-011", "a-boris"));
}

/// Профиль, чьё имя начинается с имени другого и продолжается «: », ограничивает только себя: его
/// неприземлённая запись не мешает приземлять профилю a-boris. До правки ручка выдачи читалась
/// обратно из текста по префиксу `admission a-boris:`, и запись «a-boris: x» считалась выдачей
/// самому a-boris.
#[test]
fn a_record_of_a_profile_with_a_colon_in_its_name_does_not_restrict_another_profile() {
    let repo = repo("grant-work-colon-prefix");
    repo.write(
        "doc/admission/a-boris: x.rs",
        &recheck_support::profile("a-boris: x", true, true),
    );
    commit_all(&repo, "[CHORE](cli): запись профиля", "w-012", true);

    let run = plain_done(&repo, "w-011", "a-boris");
    assert_lands(&run);
}
