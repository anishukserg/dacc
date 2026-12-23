//! Страж каталогов сценариев: удаление на успехе, сохранение на панике, уборка мёртвых pid.
#![cfg(feature = "test-helpers")]
#![expect(
    clippy::expect_used,
    reason = "помощники пробы: без корня или подложенного каталога проба не идёт"
)]

use dacc_core::test_helpers::ScenarioDir;
use std::fs;
use std::path::{Path, PathBuf};

/// pid, которого нет ни на одной ОС: выше `pid_max` Linux.
const DEAD_PID: u32 = 4_000_000_000;

/// Корень пробы теста; сам страж в нём не нужен, поэтому корень чистится руками.
fn root(test: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("scenario-dir-{test}"));
    drop(fs::remove_dir_all(&root));
    fs::create_dir_all(&root).expect("корень пробы");
    root
}

fn plant(root: &Path, dir: &str) -> PathBuf {
    let path = root.join(dir);
    fs::create_dir_all(&path).expect("подложенный каталог");
    fs::write(path.join("file"), "x").expect("файл в подложенном каталоге");
    path
}

#[cfg(target_os = "linux")]
#[test]
fn the_directory_of_a_live_process_other_than_init_is_left_alone() {
    let root = root("live-child");
    let mut child = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .expect("дочерний процесс запущен");
    let live = plant(&root, &format!("dacc-livechild-{}", child.id()));
    let dir = ScenarioDir::new(&root, "livechild");
    let kept = live.join("file").is_file();
    child.kill().expect("дочерний процесс остановлен");
    child.wait().expect("дочерний процесс собран");
    drop(dir);
    fs::remove_dir_all(&root).expect("корень пробы");
    assert!(kept, "каталог живого дочернего процесса цел");
}

#[test]
fn the_directory_is_created_under_the_root_and_removed_on_success() {
    let root = root("success");
    let dir = ScenarioDir::new(&root, "ok");
    let path = dir.path().to_path_buf();
    assert_eq!(
        path,
        root.join(format!("dacc-ok-{}", std::process::id())),
        "имя каталога — dacc-<имя>-<pid>"
    );
    assert!(path.is_dir(), "каталог создан");
    // Настоящий сценарий кладёт в каталог файлы и вложенные каталоги: `remove_dir` на таком
    // каталоге отказал бы, поэтому пустой каталог удаление не проверяет.
    fs::write(path.join("file"), "x").expect("файл сценария");
    fs::create_dir_all(path.join("nested/deeper")).expect("вложенный каталог");
    fs::write(path.join("nested/deeper/file"), "x").expect("файл во вложенном каталоге");
    drop(dir);
    assert!(
        !path.exists(),
        "на успехе каталог со всем содержимым удалён"
    );
    fs::remove_dir_all(&root).expect("корень пробы");
}

#[test]
fn the_directory_stays_when_the_test_panics() {
    let root = root("panic");
    let probe = root.clone();
    let outcome = std::thread::spawn(move || {
        let dir = ScenarioDir::new(&probe, "boom");
        fs::write(dir.join("evidence"), "x").expect("улика");
        assert!(dir.join("missing").exists(), "тест упал нарочно");
    })
    .join();
    assert!(outcome.is_err(), "поток упал");
    let kept = root.join(format!("dacc-boom-{}", std::process::id()));
    assert!(kept.join("evidence").is_file(), "на панике каталог остался");
    fs::remove_dir_all(&root).expect("корень пробы");
}

#[cfg(target_os = "linux")]
#[test]
fn directories_of_dead_processes_with_the_same_name_are_swept() {
    let root = root("sweep");
    let dead = plant(&root, &format!("dacc-sweep-{DEAD_PID}"));
    let dead_other = plant(&root, &format!("dacc-sweep-{}", DEAD_PID - 1));
    let dir = ScenarioDir::new(&root, "sweep");
    assert!(!dead.exists(), "каталог мёртвого pid убран");
    assert!(!dead_other.exists(), "и второй мёртвый pid");
    assert!(dir.path().is_dir(), "свой каталог создан");
    drop(dir);
    fs::remove_dir_all(&root).expect("корень пробы");
}

#[test]
fn live_pids_and_foreign_names_are_left_alone() {
    let root = root("keep");
    // pid 1 жив на Linux; на других ОС уборка пропускается — каталог цел и так.
    let live = plant(&root, "dacc-keep-1");
    let other_name = plant(&root, &format!("dacc-other-{DEAD_PID}"));
    let longer_name = plant(&root, &format!("dacc-keep-more-{DEAD_PID}"));
    let not_a_pid = plant(&root, "dacc-keep-abc");
    let no_prefix = plant(&root, &format!("keep-{DEAD_PID}"));
    let signed = plant(&root, &format!("dacc-keep-+{DEAD_PID}"));
    let dir = ScenarioDir::new(&root, "keep");
    for kept in [
        &live,
        &other_name,
        &longer_name,
        &not_a_pid,
        &no_prefix,
        &signed,
    ] {
        assert!(kept.join("file").is_file(), "{} цел", kept.display());
    }
    drop(dir);
    fs::remove_dir_all(&root).expect("корень пробы");
}

#[test]
fn a_leftover_of_the_same_pid_is_replaced_by_a_fresh_directory() {
    let root = root("leftover");
    let stale = plant(&root, &format!("dacc-again-{}", std::process::id()));
    let dir = ScenarioDir::new(&root, "again");
    assert_eq!(dir.path(), stale, "тот же путь");
    assert!(
        !stale.join("file").exists(),
        "остаток прошлого запуска убран"
    );
    drop(dir);
    fs::remove_dir_all(&root).expect("корень пробы");
}

#[test]
fn a_missing_root_is_created_and_a_system_temp_directory_works() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("scenario-dir-missing/nested");
    drop(fs::remove_dir_all(root.parent().expect("родитель")));
    let dir = ScenarioDir::new(&root, "fresh");
    assert!(dir.path().is_dir(), "корень создан вместе с каталогом");
    drop(dir);
    fs::remove_dir_all(root.parent().expect("родитель")).expect("корень пробы");
    let in_temp = ScenarioDir::in_temp("core-scenario-dir");
    assert!(
        in_temp.starts_with(std::env::temp_dir()),
        "корень — каталог временных файлов"
    );
}
