//! Сценарии команд work и slice (решение 15): события пишутся и коммитятся
//! инструментом, незаконный переход и приземление без доказательства
//! отвергаются до записи события.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 3 места на 2026-12-15")]

mod common;
mod work_support;

use work_support::*;

#[test]
fn start_land_drop_and_close_write_events_and_commit_them() {
    let repo = planned_repo("work-lifecycle");
    with_parent(&repo);
    // Решение 42: work start больше не пишет отдельный коммит — событие started
    // появляется в коммите work land.
    let run = repo.tool(&["work", "start", "w-001"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout
            .contains("work w-001 is planned; it will be recorded when it lands"),
        "{}",
        run.output()
    );
    assert!(state_of(&repo, "w-001").contains("planned"));

    // Без крейта полный ярус калитки не проходит, и приземление отвергается.
    let run = repo.tool(&["work", "land", "w-001"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.verdict().contains("full gate tier"), "{}", run.output());

    // Минимальный крейт, на котором полный ярус проходит, — приземление пишет
    // события started, gate и landed одним коммитом, и вердикт gate несёт msrv
    // полного яруса.
    minimal_crate(&repo);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): минимальный крейт",
        "-m",
        "Dacc-Work: w-001",
    ]);
    let run = repo.tool(&["work", "land", "w-001"]);
    assert_ok(&run);
    let files = repo.git(&["show", "--name-only", "--format=", "HEAD"]);
    // Решение 43: события дописываются в одну запись, а не в отдельные файлы.
    assert!(files.contains("journal.toml"), "{files}");
    assert!(state_of(&repo, "w-001").contains("landed"));
    // Вердикт gate в одной записи несёт msrv полного яруса.
    let journal = repo.git(&["show", "HEAD:doc/journal.toml"]);
    let msrv = format!("msrv = \"{}\"", common::PROBE_RUST);
    assert!(journal.contains(&msrv), "{journal}");

    // Срез не закрывается, пока в нём есть незавершённая работа.
    let run = repo.tool(&["slice", "close", "s-001"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().contains("w-002 not finished"),
        "{}",
        run.output()
    );

    assert_ok(&repo.tool(&["work", "drop", "w-002", "--reason", "замещена"]));
    assert!(state_of(&repo, "w-002").contains("abandoned"));
    assert_ok(&repo.tool(&["slice", "close", "s-001"]));
    let body = repo.git(&["log", "-1", "--format=%B"]);
    assert!(body.contains("Dacc-Slice: s-001"), "{body}");
    assert!(repo
        .tool(&["work", "state"])
        .stdout
        .contains("closed slices: s-001"));
}

#[test]
fn illegal_requests_are_refused_before_any_event() {
    let repo = planned_repo("work-illegal");
    let head = repo.git(&["rev-parse", "HEAD"]);
    for (args, code, reason) in [
        (vec!["work", "start", "w-009"], 1, "is not in the plan"),
        (
            vec!["work", "drop", "w-001", "--reason", " "],
            2,
            "non-empty reason",
        ),
        (vec!["slice", "close", "s-009"], 1, "is not in the plan"),
        (vec!["work", "begin", "w-001"], 2, "work start"),
    ] {
        let run = repo.tool(&args);
        assert_eq!(run.code, code, "{args:?}: {}", run.output());
        assert!(run.verdict().contains(reason), "{args:?}: {}", run.output());
    }
    assert_eq!(
        repo.git(&["rev-parse", "HEAD"]),
        head,
        "отказ создал коммит"
    );

    // Решение 42: work start не пишет коммит и не меняет стадию — повторный
    // start проходит и ничего не пишет.
    assert_eq!(repo.tool(&["work", "start", "w-001"]).code, 0);
    assert_eq!(repo.tool(&["work", "start", "w-001"]).code, 0);
    assert!(state_of(&repo, "w-001").contains("planned"));

    // Коммит без трейлера этой работы не приземляет её: основание проверяется до
    // полного яруса.
    repo.write("x.txt", "x\n");
    repo.git(&["add", "x.txt"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): чужая работа",
        "-m",
        "Dacc-Work: w-002",
    ]);
    let run = repo.tool(&["work", "land", "w-001"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().contains("is not based on work w-001"),
        "{}",
        run.output()
    );
    assert_eq!(
        repo.git(&["status", "--short", "doc/journal"]),
        "",
        "отказ оставил файлы журнала"
    );
}

/// Пустой предмет вида доказательства — отказ, а не тихо отсутствие вида.
#[test]
fn proof_flags_refuse_an_empty_subject_and_repeats() {
    let repo = planned_repo("work-proof-flags");
    minimal_crate(&repo);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): минимальный крейт",
        "-m",
        "Dacc-Work: w-001",
    ]);
    for args in [
        vec!["work", "land", "w-001", "--red-before", " "],
        vec![
            "work",
            "land",
            "w-001",
            "--anti-vacuum",
            "x",
            "--anti-vacuum",
            "y",
        ],
    ] {
        let run = repo.tool(&args);
        assert_eq!(run.code, 2, "{args:?}: {}", run.output());
    }
}

/// Запись журнала под межпроцессным локом (работа w-journal-lock):
/// параллельный процесс получает отказ с кодом причины, а не теряет событие.
#[test]
fn journal_write_is_locked_across_processes() {
    let repo = planned_repo("work-journal-lock");
    minimal_crate(&repo);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): минимальный крейт",
        "-m",
        "Dacc-Work: w-001",
    ]);

    let lock = repo.path(".git/dacc-journal.lock"); // держит живой процесс: мы сами
    std::fs::write(&lock, format!("{}", std::process::id())).unwrap();
    let args = ["work", "drop", "w-001", "--reason", "занято"];
    let refused = repo.tool_env(&args, &[("DACC_JOURNAL_LOCK_WAIT", "1")]);
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(refused.verdict().contains("lock"), "{}", refused.output());
    // Событие не потеряно и не записано: работа не тронута.
    assert!(
        state_of(&repo, "w-001").contains("planned"),
        "{}",
        state_of(&repo, "w-001")
    );

    std::fs::remove_file(&lock).unwrap();
    assert_ok(&repo.tool(&["work", "drop", "w-001", "--reason", "свободно"]));
}

/// Отказ коммита события откатывает запись журнала целиком: файла нет в
/// дереве и нет в staged-индексе git, и работа остаётся запланированной
/// (работа w-journal-transaction).
#[test]
fn failed_commit_leaves_the_index_clean() {
    let repo = planned_repo("work-rollback");
    // Хук отказывает: коммит события падает после записи файла.
    repo.executable("hooks/commit-msg", "#!/bin/sh\nexit 1\n");

    let run = repo.tool(&["work", "drop", "w-001", "--reason", "не нужна"]);
    assert_ne!(run.code, 0, "{}", run.output());
    assert!(run.stdout.contains("commit-failed"), "{}", run.output());
    let status = repo.git(&["status", "--porcelain"]);
    assert!(
        !status.contains("journal.toml"),
        "след записи в дереве или индексе: {status}"
    );
    assert!(
        state_of(&repo, "w-001").contains("planned"),
        "{}",
        state_of(&repo, "w-001")
    );
}
