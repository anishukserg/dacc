//! Замок каталога сборки и отметка часа (правка круга 1 работы w-build-dir-sweep): занятый общий
//! замок пропускает каталог целиком, исключительный держится до конца удаления, пропуск отметки не
//! ставит, а отказанный каталог получает отметку и не повторяется в каждом прогоне.

use super::*;
use std::cell::RefCell;
use std::fs::TryLockError;
use std::rc::Rc;

fn hour_mark(build: &Build) -> PathBuf {
    build.dir.join(used::JOURNAL_DIR).join(MARK)
}

fn lock_file(build: &Build) -> PathBuf {
    build.dir.join(used::JOURNAL_DIR).join(inuse::USE_LOCK)
}

/// Чистка с «сейчас» и отметкой часа, как у `finish` и команды.
fn marked(build: &Build) -> SweepReport {
    let root = build.base.join("repo");
    sweep_marked(&build.dir, &plan(&root, None))
}

#[test]
fn a_shared_lock_skips_the_directory_and_names_the_reason_and_leaves_no_mark() {
    let build = Build::new("busy");
    let old = unit(&build, OLD, SECS + 1);
    let building = inuse::hold(&build.dir).expect("общий замок");
    let report = marked(&build);
    assert_eq!(living(&old), 4, "каталог занят — ничего не удалено");
    assert_eq!(report.skipped.as_deref(), Some(inuse::IN_PROGRESS));
    assert!(report.profiles.is_empty());
    assert!(!report.settled());
    assert!(
        report.line().contains(inuse::IN_PROGRESS),
        "{}",
        report.line()
    );
    assert!(
        report.as_json().contains(inuse::IN_PROGRESS),
        "{}",
        report.as_json()
    );
    assert!(
        !hour_mark(&build).exists(),
        "после пропуска отметки часа нет"
    );
    drop(building);
    let report = marked(&build);
    assert_eq!(living(&old), 0, "замок отпущен — чистка идёт");
    assert!(report.skipped.is_none());
    assert!(hour_mark(&build).exists(), "после чистки отметка есть");
}

#[test]
fn several_shared_locks_coexist_and_the_exclusive_one_waits_for_all() {
    let build = Build::new("shared");
    let old = unit(&build, OLD, SECS + 1);
    let first = inuse::hold(&build.dir).expect("первый");
    let second = inuse::hold(&build.dir).expect("второй: общие замки уживаются");
    drop(first);
    assert_eq!(
        build.sweep(false).skipped.as_deref(),
        Some(inuse::IN_PROGRESS)
    );
    drop(second);
    assert!(build.sweep(false).skipped.is_none());
    assert_eq!(living(&old), 0);
}

#[test]
fn a_dry_run_is_skipped_by_a_held_lock_too() {
    let build = Build::new("busy-dry");
    unit(&build, OLD, SECS + 1);
    let _building = inuse::hold(&build.dir).expect("общий замок");
    assert_eq!(
        build.sweep(true).skipped.as_deref(),
        Some(inuse::IN_PROGRESS)
    );
}

#[test]
fn a_missing_directory_takes_no_lock_and_is_not_created() {
    let build = Build::bare("absent");
    let absent = build.base.join("absent");
    assert!(inuse::hold(&absent).is_none());
    assert!(!absent.exists());
}

/// Приёмник строк ожидания: каждая запись уходит в канал.
struct Said(std::sync::mpsc::Sender<String>);

impl std::io::Write for Said {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let _ = self.0.send(String::from_utf8_lossy(buf).into_owned());
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_build_waits_for_a_sweep_and_says_so_once_then_goes_on() {
    let build = Build::new("waits-for-sweep");
    let sweeping = inuse::exclusive(&build.dir).expect("чистка держит каталог");
    let (sender, receiver) = std::sync::mpsc::channel();
    let dir = build.dir.clone();
    let waiter = std::thread::spawn(move || inuse::hold_noting(&dir, &mut Said(sender)).is_some());
    let line = receiver
        .recv_timeout(Duration::from_secs(30))
        .expect("строка ожидания до снятия замка");
    assert_eq!(
        line,
        format!(
            "dacc: waiting for a sweep of {} to finish\n",
            build.dir.display()
        )
    );
    assert!(
        !waiter.is_finished(),
        "сборка ждёт, пока чистка держит замок"
    );
    drop(sweeping);
    assert!(waiter.join().expect("поток"), "замок снят — сборка идёт");
    assert!(receiver.try_recv().is_err(), "строка одна");
}

#[test]
fn a_free_directory_is_taken_at_once_without_a_word() {
    let build = Build::new("no-wait");
    let (sender, receiver) = std::sync::mpsc::channel();
    let building = inuse::hold_noting(&build.dir, &mut Said(sender));
    assert!(building.is_some());
    assert!(receiver.try_recv().is_err(), "ждать нечего — строки нет");
}

/// Наблюдатель между приговором и удалением; снимается вместе со значением.
struct Watch;

impl Watch {
    fn set(hook: clean::Hook) -> Watch {
        clean::BEFORE_REMOVAL.with(|slot| *slot.borrow_mut() = Some(hook));
        Watch
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        clean::BEFORE_REMOVAL.with(|slot| *slot.borrow_mut() = None);
    }
}

/// Блокировка файла `path` общим замком чужим открытием: занят ли он кем-то.
fn is_held(path: &Path) -> bool {
    let file = File::open(path).expect("замок открывается");
    matches!(file.try_lock_shared(), Err(TryLockError::WouldBlock))
}

#[test]
fn the_cargo_locks_and_the_directory_lock_are_held_until_each_removal_is_done() {
    let build = Build::new("held-while-removing");
    let old = unit(&build, OLD, SECS + 1);
    let cargo = build.at(".cargo-build-lock");
    fs::write(&cargo, "").expect("замок cargo");
    let ours = lock_file(&build);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&seen);
    let _watch = Watch::set(Box::new(move |_| {
        // Файл замка создан к этому часу: чистка взяла его до первого удаления.
        let held = [cargo.clone(), ours.clone()].map(|path| is_held(&path));
        log.borrow_mut().push(held);
    }));
    build.sweep(false);
    assert_eq!(living(&old), 0);
    let seen = seen.borrow();
    assert_eq!(seen.len(), 4, "по разу перед каждым удалением");
    assert!(
        seen.iter().all(|held| *held == [true, true]),
        "замок cargo и замок каталога держатся: {seen:?}"
    );
    drop(seen);
    assert!(
        !is_held(&build.at(".cargo-build-lock")),
        "после чистки отпущены"
    );
    assert!(!is_held(&lock_file(&build)));
}

#[test]
fn a_refused_directory_gets_the_hour_mark_so_that_its_line_comes_once_an_hour() {
    let build = Build::new("refused-mark");
    let old = unit(&build, OLD, SECS + 1);
    let as_root = sweep_marked(&build.dir, &plan(&build.dir, None));
    assert!(as_root.refused.is_some());
    assert_eq!(living(&old), 4);
    assert!(hour_mark(&build).exists(), "отказ ставит отметку часа");
    assert!(!due(&build.dir, NOW), "в этот час строки больше не будет");
    assert!(due(&build.dir, NOW + HOUR), "через час отказ скажут снова");
}

#[test]
fn a_dry_run_of_a_refused_directory_leaves_no_mark() {
    let build = Build::new("refused-dry");
    let dry = SweepPlan {
        dry_run: true,
        ..plan(&build.dir, None)
    };
    assert!(sweep_marked(&build.dir, &dry).refused.is_some());
    assert!(!hour_mark(&build).exists());
}

#[test]
fn a_directory_that_does_not_exist_is_refused_and_is_not_created_by_the_mark() {
    let build = Build::bare("refused-absent");
    let absent = build.base.join("absent");
    let root = build.base.join("repo");
    let report = sweep_marked(&absent, &plan(&root, None));
    assert!(report.refused.is_some());
    assert!(!absent.exists(), "отметка не заводит каталог сборки");
}

#[test]
fn a_linked_directory_with_a_journal_is_named_so_that_the_sweep_can_refuse_it() {
    let build = Build::new("linked-known");
    build.journal(&[]);
    let link = build.base.join("link");
    std::os::unix::fs::symlink(&build.dir, &link).expect("ссылка");
    assert_eq!(
        known_dirs(std::slice::from_ref(&link)),
        std::slice::from_ref(&link)
    );
    let root = build.base.join("repo");
    let report = sweep_dir(&link, &plan(&root, None));
    let why = report.refused.as_deref().expect("отказ");
    assert!(why.contains("symbolic link"), "{why}");
}
