//! Гонка снятия брошенной блокировки (работа w-lock-takeover).
//!
//! Бинарь не отдаёт гонку детерминированно: окно между «ожидающий признал
//! держателя умершим» и «снял файл» — микросекунды. Поэтому сценарий
//! подключает файл `src/lock.rs` напрямую (модуль знает только std) и
//! вклинивается в это окно точкой наблюдения `acquire_with`: пока ожидающий B
//! стоит между приговором и снятием, второй ожидающий A успевает снять
//! брошенную блокировку и создать свою. Порядок шагов задан кодом, а не
//! временем, поэтому тест не мигает.
#![expect(clippy::excessive_nesting, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 6 мест на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 5 мест на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 6 мест на 2026-12-15")]

#[expect(dead_code, reason = "модуль подключён целиком, тесту нужна часть")]
#[path = "../../src/lock.rs"]
mod lock;

use lock::Lock;
use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// Каталог сценария под целевым каталогом сборки.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dacc-lock-race-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("каталог сценария создан");
    dir
}

/// Номер завершённого и подобранного процесса: заведомо мёртвый держатель.
fn dead_pid() -> u32 {
    let mut child = Command::new("true").spawn().expect("процесс запущен");
    let pid = child.id();
    child.wait().expect("процесс завершён");
    pid
}

fn stale_lock(dir: &Path) -> PathBuf {
    let path = dir.join("stale.lock");
    fs::write(&path, format!("{}\n", dead_pid())).expect("брошенная блокировка записана");
    path
}

#[test]
fn second_waiter_does_not_remove_a_lock_taken_over_meanwhile() {
    let dir = scratch("takeover");
    let path = stale_lock(&dir);
    let mine = RefCell::new(None);
    let fired = Cell::new(false);
    // B признал держателя умершим; в этот момент A снимает его и берёт замок.
    let a_takes_over = || {
        if !fired.replace(true) {
            let a = Lock::acquire(&path, Duration::from_secs(5)).expect("A снимает брошенную");
            *mine.borrow_mut() = Some(a);
        }
    };
    let b = Lock::acquire_with(&path, Duration::from_millis(600), &a_takes_over);
    assert!(
        mine.borrow().is_some(),
        "сценарий не дошёл до захвата вторым ожидающим"
    );
    assert!(
        b.is_err(),
        "B получил блокировку, которую держит A: два держателя"
    );
    let holder = fs::read_to_string(&path).expect("блокировка A на месте");
    assert_eq!(holder.trim(), std::process::id().to_string());
}

#[test]
fn dead_holder_is_still_taken_over_and_leaves_no_tombstone() {
    let dir = scratch("plain");
    let path = stale_lock(&dir);
    let lock = Lock::acquire(&path, Duration::from_secs(5)).expect("брошенная блокировка снята");
    let holder = fs::read_to_string(&path).expect("блокировка на месте");
    assert_eq!(holder.trim(), std::process::id().to_string());
    drop(lock);
    let left: Vec<_> = fs::read_dir(&dir)
        .expect("каталог читается")
        .flatten()
        .map(|entry| entry.file_name())
        .collect();
    assert!(left.is_empty(), "после снятия остались файлы: {left:?}");
}

#[test]
fn live_holder_is_not_taken_over() {
    let dir = scratch("live");
    let path = dir.join("live.lock");
    let first = Lock::acquire(&path, Duration::from_secs(5)).expect("первая взята");
    let second = Lock::acquire(&path, Duration::from_millis(300));
    assert!(second.is_err(), "живую блокировку сняли");
    drop(first);
}

#[cfg(unix)]
#[test]
fn liveness_without_proc_is_asked_from_kill() {
    // Путь macOS: /proc нет, вопрос уходит команде `kill -0`.
    assert!(lock::alive_by_kill(std::process::id()), "свой процесс жив");
    assert!(!lock::alive_by_kill(dead_pid()), "завершённый процесс жив");
}
