//! Гонка журнала (работа w-journal-race): `commit` и `work done` берут журнальный замок до замка
//! коммита, а откат записи не стирает событие, уже вошедшее в HEAD. Случай 2026-12-15:
//! перепорождение долгого `commit` подобрало событие параллельного `work drop`, и тот откатил
//! событие в рабочем дереве.
//!
//! Гонка детерминирована порядком, а не временем: `regen_command` репозитория запускает в фоне
//! `work drop` и держит коммит, пока событие не появится в журнале рабочего дерева (до правки
//! оно появляется сразу) или не истечёт предел ожидания (после правки drop ждёт замок и события
//! нет).

mod common;
mod done_support;
mod work_support;

use common::{Run, BIN};
use done_support::{done_repo, feature};
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};
use work_support::planned_repo;

const JOURNAL: &str = "doc/journal.toml";
const FEATURE: &str = "[FEAT](cli): новый файл\n\nDacc-Work: w-001\n";

/// Сколько генератор ждёт события в журнале: после правки оно не появится, и это ожидание
/// и есть время, которое коммит держит замки.
const EVENT_WAIT_TENTHS: u32 = 100;

/// Скрипт `regen_command`: только первый запуск (коммит самого drop порождает снова, и тот
/// запуск не должен порождать drop второй раз): `work drop w-002` в фоне со своим кодом возврата в `<out>/drop.code`,
/// затем ожидание события abandoned в журнале.
fn generator(out: &Path) -> String {
    let out = out.display();
    format!(
        "#!/bin/sh\n\
         mkdir '{out}/once' 2>/dev/null || exit 0\n\
         ( '{BIN}' work drop w-002 --reason 'замещена'; echo $? > '{out}/drop.code' ) \
         > '{out}/drop.out' 2>&1 < /dev/null &\n\
         n=0\n\
         while [ $n -lt {EVENT_WAIT_TENTHS} ]; do\n\
         \x20 if grep -q abandoned {JOURNAL} 2>/dev/null; then exit 0; fi\n\
         \x20 sleep 0.1\n\
         \x20 n=$((n+1))\n\
         done\n"
    )
}

/// Репозиторий с генератором в `regen_command` и новым файлом для коммита.
fn racing_repo(name: &str) -> (common::TempRepo, std::path::PathBuf) {
    let repo = planned_repo(name);
    let out = repo.beside("race");
    fs::create_dir_all(&out).unwrap_or_default();
    repo.write("dacc.toml", "regen_command = \"./gen.sh\"\n");
    repo.executable("gen.sh", &generator(&out));
    repo.commit_work("[CHORE](cli): генератор", "w-001");
    repo.write("new.txt", "new\n");
    (repo, out)
}

/// Код возврата фонового `work drop`: ждёт, пока он запишет файл кода.
fn drop_code(out: &Path) -> String {
    let code = out.join("drop.code");
    let started = Instant::now();
    while !code.exists() && started.elapsed() < Duration::from_secs(120) {
        std::thread::sleep(Duration::from_millis(100));
    }
    fs::read_to_string(&code)
        .unwrap_or_default()
        .trim()
        .to_owned()
}

fn commit_new(repo: &common::TempRepo, env: &[(&str, &str)]) -> Run {
    let message = repo.outside("message.txt", FEATURE);
    let message = message.to_string_lossy();
    repo.tool_env(&["commit", "-F", &message, "--", "new.txt"], env)
}

/// `commit` с долгим `regen_command` и параллельный `work drop`: событие abandoned входит ровно
/// в один коммит — коммит drop, — коммит команды `commit` журнала не несёт, а журнал рабочего
/// дерева равен HEAD.
#[test]
fn commit_does_not_take_the_journal_event_of_a_parallel_drop() {
    let (repo, out) = racing_repo("journal-race-drop");
    let run = commit_new(&repo, &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    let drop = drop_code(&out);
    let drop_out = fs::read_to_string(out.join("drop.out")).unwrap_or_default();
    assert_eq!(drop, "0", "drop: {drop_out}");

    let status = repo.git(&["status", "--porcelain"]);
    assert!(
        status.trim().is_empty(),
        "дерево отличается от HEAD: {status}"
    );
    let journal = fs::read_to_string(repo.path(JOURNAL)).unwrap_or_default();
    assert_eq!(
        journal.matches("event = \"abandoned\"").count(),
        1,
        "{journal}"
    );

    let carriers = repo.git(&[
        "log",
        "--format=%H",
        "-S",
        "event = \"abandoned\"",
        "--",
        JOURNAL,
    ]);
    assert_eq!(carriers.lines().count(), 1, "{carriers}");
    let message = repo.git(&["log", "-1", "--format=%B", carriers.trim()]);
    assert!(message.contains("Dacc-Work: w-002"), "{message}");
    assert!(message.contains("Reason: замещена"), "{message}");

    let feature = repo.git(&["log", "--format=%H", "--grep", "новый файл"]);
    assert_eq!(feature.lines().count(), 1, "{feature}");
    let files = repo.git(&["show", "--name-only", "--format=", feature.trim()]);
    assert_eq!(
        files.trim(),
        "new.txt",
        "коммит команды commit несёт журнал: {files}"
    );
}

/// Журнальный замок держит другой живой процесс: `commit` отказывает кодом lock-not-acquired по
/// сроку `DACC_JOURNAL_LOCK_WAIT`, не трогая дерево, а без замка — коммитит.
#[test]
fn commit_waits_for_the_journal_lock_and_refuses_with_a_code() {
    let repo = planned_repo("journal-race-lock");
    repo.write("new.txt", "new\n");
    let lock = repo.path(".git/dacc-journal.lock");
    fs::write(&lock, format!("{}\n", std::process::id())).unwrap_or_default();
    let head = repo.git(&["rev-parse", "HEAD"]);

    let run = commit_new(&repo, &[("DACC_JOURNAL_LOCK_WAIT", "1")]);
    assert_eq!(run.code, 3, "{}", run.output());
    assert!(
        run.output().contains("lock-not-acquired"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().contains("journal write is locked"),
        "{}",
        run.output()
    );
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
    assert!(lock.exists(), "чужой замок снят");

    fs::remove_file(&lock).unwrap_or_default();
    let free = commit_new(&repo, &[("DACC_JOURNAL_LOCK_WAIT", "1")]);
    assert_eq!(free.code, 0, "{}", free.output());
}

/// Команда записи журнала входит в коммит внутренним входом: замок не повторный, и срок ожидания
/// в одну секунду не мешает записи, которой нечего ждать, кроме самой себя.
#[test]
fn a_journal_write_does_not_wait_for_its_own_lock() {
    let repo = planned_repo("journal-race-nested");
    let run = repo.tool_env(
        &["work", "drop", "w-002", "--reason", "замещена"],
        &[("DACC_JOURNAL_LOCK_WAIT", "1")],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(!repo.path(".git/dacc-journal.lock").exists());
    assert!(!repo.path(".git/dacc-commit.lock").exists());
}

/// `work done` при занятом журнальном замке отказывает кодом lock-not-acquired до калитки.
#[test]
fn work_done_refuses_with_a_code_while_the_journal_is_locked() {
    let repo = done_repo("journal-race-done-locked");
    feature(&repo);
    let lock = repo.path(".git/dacc-journal.lock");
    fs::write(&lock, format!("{}\n", std::process::id())).unwrap_or_default();
    let head = repo.git(&["rev-parse", "HEAD"]);

    let run = repo.tool_env(
        &[
            "work",
            "done",
            "w-002",
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
        ],
        &[("DACC_JOURNAL_LOCK_WAIT", "1")],
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.output().contains("lock-not-acquired"),
        "{}",
        run.output()
    );
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
}

/// `work done` держит журнальный замок только вокруг перепорождения и отпускает его до записи
/// журнала: ни одно из двух мест не ждёт замок другого, срок в одну секунду достаточен.
#[test]
fn work_done_does_not_wait_for_its_own_lock() {
    let repo = done_repo("journal-race-done-nested");
    repo.write(
        "dacc.toml",
        "doctest_floor = \"1\"\nregen_command = \"./gen.sh\"\n",
    );
    repo.executable("gen.sh", "#!/bin/sh\ncp source.txt generated.txt\n");
    repo.write("source.txt", "one\n");
    repo.write("generated.txt", "one\n");
    done_support::fold_into_root(&repo);
    feature(&repo);
    let attack = "/// ```compile_fail,E0308\n/// let _: u8 = \"x\";\n/// ```\npub struct A1;\n";
    repo.write(
        "src/lib.rs",
        &format!("{}\n{attack}", done_support::LIB_AFTER),
    );
    repo.write("source.txt", "two\n");

    let run = repo.tool_env(
        &[
            "work",
            "done",
            "w-002",
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
            "source.txt",
        ],
        &[("DACC_JOURNAL_LOCK_WAIT", "1")],
    );
    work_support::assert_ok(&run);
    assert_eq!(repo.git(&["show", "HEAD:generated.txt"]), "two\n");
}
