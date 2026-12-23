//! Чистка на настоящих каталогах: что удалено, что оставлено и почему (работа w-build-dir-sweep).

use super::*;
use dacc_core::test_helpers::ScenarioDir;
use std::fs::File;
use std::time::{Duration, UNIX_EPOCH};

mod fresh;
mod locks;

const NOW: u64 = 1_800_000_000;
const WINDOW: u64 = 3;
const SECS: u64 = WINDOW * DAY;

const OLD: &str = "aaaaaaaaaaaaaaaa";
const USED: &str = "bbbbbbbbbbbbbbbb";
const LAPSED: &str = "cccccccccccccccc";
const YOUNG: &str = "dddddddddddddddd";
const EDGE: &str = "eeeeeeeeeeeeeeee";

/// Каталог сборки с профилем `debug` под временным корнем.
pub(super) struct Build {
    /// Страж каталога теста: убирает его, когда тест прошёл, и оставляет, когда упал.
    _guard: ScenarioDir,
    pub(super) base: PathBuf,
    pub(super) dir: PathBuf,
}

impl Build {
    /// Пустой каталог теста под временным и в нём `target` без профилей; каталог уйдёт со стражем.
    pub(super) fn bare(name: &str) -> Build {
        let guard = ScenarioDir::in_temp(&format!("sweep-{name}"));
        let base = guard.path().to_path_buf();
        let dir = base.join("target");
        fs::create_dir_all(&dir).expect("каталог");
        Build {
            _guard: guard,
            base,
            dir,
        }
    }

    fn new(name: &str) -> Build {
        let build = Build::bare(name);
        for sub in [".fingerprint", "deps", "build", "examples", "incremental"] {
            fs::create_dir_all(build.at(sub)).expect("профиль");
        }
        build
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.dir.join("debug").join(rel)
    }

    /// Файл с временем изменения `age` секунд назад.
    fn file(&self, rel: &str, age: u64) -> PathBuf {
        let path = self.at(rel);
        fs::create_dir_all(path.parent().expect("родитель")).expect("каталог");
        let file = File::create(&path).expect("файл");
        file.set_len(2048).expect("размер");
        file.set_modified(UNIX_EPOCH + Duration::from_secs(NOW - age))
            .expect("время");
        path
    }

    /// Каталог с файлом внутри; оба — `age` секунд назад.
    fn entry(&self, rel: &str, age: u64) -> PathBuf {
        let path = self.at(rel);
        self.file(&format!("{rel}/inner"), age);
        set_age(&path, age);
        path
    }

    /// Журнал: хэш и сколько секунд назад использован.
    fn journal(&self, rows: &[(&str, u64)]) {
        let place = self.dir.join(used::JOURNAL_DIR);
        fs::create_dir_all(&place).expect("каталог журнала");
        let text: String = rows
            .iter()
            .map(|(hash, age)| [hash, "\t", &(NOW - age).to_string(), "\n"].concat())
            .collect();
        fs::write(place.join(used::JOURNAL_FILE), text).expect("журнал");
    }

    /// Чистка с корнем репозитория рядом с каталогом сборки: `target` допущен.
    fn sweep(&self, dry_run: bool) -> SweepReport {
        let root = self.base.join("repo");
        let plan = SweepPlan {
            dry_run,
            ..plan(&root, None)
        };
        sweep_dir(&self.dir, &plan)
    }
}

fn plan<'a>(root: &'a Path, home: Option<&'a Path>) -> SweepPlan<'a> {
    SweepPlan {
        window_days: WINDOW,
        now: NOW,
        dry_run: false,
        root,
        home,
    }
}

fn set_age(path: &Path, age: u64) {
    let time = UNIX_EPOCH + Duration::from_secs(NOW - age);
    File::open(path)
        .and_then(|file| file.set_modified(time))
        .expect("время");
}

/// Четыре вида записей одного хэша: `.fingerprint`, `deps`, `build`, `examples`.
fn unit(build: &Build, hash: &str, age: u64) -> [PathBuf; 4] {
    [
        build.entry(&format!(".fingerprint/syn-{hash}"), age),
        build.file(&format!("deps/libsyn-{hash}.rmeta"), age),
        build.entry(&format!("build/syn-{hash}"), age),
        build.file(&format!("examples/ex-{hash}"), age),
    ]
}

/// Сколько из путей существует.
fn living(paths: &[PathBuf]) -> usize {
    paths.iter().map(|path| usize::from(path.exists())).sum()
}

#[test]
fn what_no_journal_run_used_for_longer_than_the_window_is_removed_and_the_rest_stays() {
    let build = Build::new("basic");
    let old = unit(&build, OLD, SECS + 1);
    let used = unit(&build, USED, SECS + 1);
    let young = unit(&build, YOUNG, 60);
    build.journal(&[(USED, 60)]);
    let report = build.sweep(false);
    assert!(report.refused.is_none(), "{:?}", report.refused);
    assert_eq!(living(&old), 0, "неизвестный и старый удалён");
    assert_eq!(
        living(&used),
        4,
        "использованный остаётся при старых файлах"
    );
    assert_eq!(living(&young), 4, "неизвестный и молодой остаётся");
    // Четыре записи; в каждом из двух каталогов один файл, два килобайта у каждого файла.
    assert_eq!(report.removed, 4);
    assert_eq!(report.bytes, 2048 * 4);
    assert_eq!(report.profiles[0].kept, 8);
}

#[test]
fn the_window_is_exclusive_at_its_edge_for_the_journal_and_for_the_file_time() {
    let build = Build::new("edge");
    let known_edge = unit(&build, EDGE, 0);
    let known_past = unit(&build, LAPSED, SECS + 1);
    let unknown_edge = unit(&build, OLD, SECS);
    let unknown_past = unit(&build, YOUNG, SECS + 1);
    build.journal(&[(EDGE, SECS), (LAPSED, SECS + 1)]);
    build.sweep(false);
    assert_eq!(living(&known_edge), 4, "ровно окно по журналу — остаётся");
    assert_eq!(
        living(&known_past),
        0,
        "журнал знает хэш давно и файл давний: удаляется"
    );
    assert_eq!(
        living(&unknown_edge),
        4,
        "ровно окно по времени записи — остаётся"
    );
    assert_eq!(living(&unknown_past), 0);
}

#[test]
fn the_incremental_cache_is_judged_by_its_newest_entry() {
    let build = Build::new("incremental");
    let stale = build.entry("incremental/dacc_scan-0e4y368fvo64a", SECS + 10);
    let live = build.entry("incremental/dacc_work-0e4y368fvo64a", SECS + 10);
    build.file("incremental/dacc_work-0e4y368fvo64a/s-1/new", 60);
    set_age(&build.at("incremental/dacc_work-0e4y368fvo64a"), SECS + 10);
    let other = build.entry("incremental/not-a-hash", SECS + 10);
    let report = build.sweep(false);
    assert!(!stale.exists());
    assert!(live.exists(), "новая запись внутри держит весь каталог");
    assert!(other.exists(), "имя не той формы не трогается");
    assert_eq!(report.removed, 1);
}

#[test]
fn the_incremental_window_is_exclusive_at_its_edge() {
    let build = Build::new("incremental-edge");
    let at_edge = build.entry("incremental/dacc_scan-0e4y368fvo64a", SECS);
    let past_edge = build.entry("incremental/dacc_work-0e4y368fvo64a", SECS + 1);
    let report = build.sweep(false);
    assert!(
        at_edge.exists(),
        "ровно окно по самой новой записи — остаётся"
    );
    assert!(!past_edge.exists(), "на секунду старше окна — удаляется");
    assert_eq!(report.removed, 1);
}

#[test]
fn a_held_cargo_lock_skips_the_profile_and_names_it() {
    let build = Build::new("locks");
    let old = unit(&build, OLD, SECS + 1);
    let lock = build.at(".cargo-build-lock");
    fs::write(&lock, "").expect("замок");
    let held = File::open(&lock).expect("замок");
    held.lock().expect("замок cargo занят");
    let report = build.sweep(false);
    assert_eq!(living(&old), 4, "занятый замок — ничего не удалено");
    let why = report.profiles[0].skipped.as_deref().expect("пропуск");
    assert!(
        why.contains(".cargo-build-lock") && why.contains("held"),
        "{why}"
    );
    assert!(!report.settled());
    assert!(report.line().contains("skipped debug"), "{}", report.line());
    drop(held);
    let report = build.sweep(false);
    assert_eq!(living(&old), 0, "замок отпущен — чистка идёт");
    assert!(report.profiles[0].skipped.is_none());
}

#[test]
fn every_one_of_the_three_cargo_locks_stops_the_sweep() {
    for name in [".cargo-lock", ".cargo-build-lock", ".cargo-artifact-lock"] {
        let build = Build::new(&format!("lock{}", name.len()));
        let old = unit(&build, OLD, SECS + 1);
        // Два других замка свободны: профиль остановил именно этот.
        for other in [".cargo-lock", ".cargo-build-lock", ".cargo-artifact-lock"] {
            fs::write(build.at(other), "").expect("замок");
        }
        let held = File::open(build.at(name)).expect("замок");
        held.lock_shared().expect("общий замок");
        let report = build.sweep(false);
        assert_eq!(living(&old), 4, "{name}");
        let why = report.profiles[0].skipped.as_deref().expect("пропуск");
        assert!(why.contains(name), "{why}");
    }
}

#[test]
fn a_link_is_neither_removed_nor_followed() {
    let build = Build::new("links");
    let outside = build.base.join("outside");
    fs::create_dir_all(&outside).expect("каталог вне");
    let precious = outside.join("precious");
    fs::write(&precious, "keep").expect("файл");
    set_age(&precious, SECS + 100);
    let link = build.at(&format!("deps/libsyn-{OLD}.rmeta"));
    std::os::unix::fs::symlink(&precious, &link).expect("ссылка на файл");
    let dir_link = build.at(&format!(".fingerprint/syn-{OLD}"));
    std::os::unix::fs::symlink(&outside, &dir_link).expect("ссылка на каталог");
    let cache = build.at("incremental/dacc_scan-0e4y368fvo64a");
    std::os::unix::fs::symlink(&outside, &cache).expect("ссылка на кэш");
    let report = build.sweep(false);
    for path in [&link, &dir_link, &cache] {
        fs::symlink_metadata(path).expect("ссылка на месте");
    }
    assert!(precious.exists(), "цель ссылки не тронута");
    assert_eq!(report.removed, 0);
}

#[test]
fn a_linked_subdirectory_of_the_profile_is_not_read() {
    let build = Build::new("linked-sub");
    let outside = build.base.join("outside");
    fs::create_dir_all(&outside).expect("каталог вне");
    let victim = outside.join(format!("libsyn-{OLD}.rmeta"));
    fs::write(&victim, "x").expect("файл");
    set_age(&victim, SECS + 100);
    fs::remove_dir_all(build.at("deps")).expect("снять deps");
    std::os::unix::fs::symlink(&outside, build.at("deps")).expect("ссылка");
    build.sweep(false);
    assert!(victim.exists(), "каталог-ссылка deps не проходится");
}

#[test]
fn names_of_another_form_and_the_files_of_the_profile_root_stay() {
    let build = Build::new("forms");
    let keep = [
        build.file("dacc", SECS * 9),
        build.file(".cargo-lock", SECS * 9),
        build.file("libsyn-aaaaaaaaaaaaaaaa.rlib", SECS * 9),
        build.file("deps/libsyn.rlib", SECS * 9),
        build.file("deps/libsyn-aaaaaaaaaaaaaaa.rlib", SECS * 9),
        build.file("deps/readme", SECS * 9),
        build.file(&format!("deps/nested/libsyn-{OLD}.rmeta"), SECS * 9),
        build.dir.join("dacc-run").join(format!("run-{OLD}.log")),
        build.dir.join("CACHEDIR.TAG"),
    ];
    for path in &keep {
        if !path.exists() {
            fs::create_dir_all(path.parent().expect("родитель")).expect("каталог");
            fs::write(path, "x").expect("файл");
        }
        set_age(path, SECS * 9);
    }
    let report = build.sweep(false);
    assert_eq!(living(&keep), keep.len());
    assert_eq!(report.removed, 0);
}

#[test]
fn a_dry_run_names_what_a_run_removes_and_removes_nothing() {
    let build = Build::new("dry");
    let old = unit(&build, OLD, SECS + 1);
    let dry = build.sweep(true);
    assert_eq!(living(&old), 4, "сухой прогон ничего не удаляет");
    assert_eq!(dry.removed, 4);
    assert!(
        dry.line().contains("would remove 4 entries"),
        "{}",
        dry.line()
    );
    let real = build.sweep(false);
    assert_eq!(living(&old), 0);
    assert_eq!((real.removed, real.bytes), (dry.removed, dry.bytes));
    assert!(real.line().contains("removed 4 entries"), "{}", real.line());
}

#[test]
fn the_filesystem_root_the_home_and_the_repository_root_are_refused_and_nothing_goes() {
    let build = Build::new("guard");
    let old = unit(&build, OLD, SECS + 1);
    // Каталог сборки — сам корень репозитория или домашний каталог: отказ, записи на месте.
    let as_root = sweep_dir(&build.dir, &plan(&build.dir, None));
    assert!(as_root
        .refused
        .as_deref()
        .is_some_and(|why| why.contains("repository root")));
    let as_home = sweep_dir(&build.dir, &plan(&build.base, Some(&build.dir)));
    assert!(as_home
        .refused
        .as_deref()
        .is_some_and(|why| why.contains("home directory")));
    let slash = sweep_dir(Path::new("/"), &plan(&build.base, None));
    assert!(slash
        .refused
        .as_deref()
        .is_some_and(|why| why.contains("filesystem root")));
    assert_eq!(living(&old), 4);
    assert!(as_root.line().contains("refused"), "{}", as_root.line());
    assert!(!as_root.settled());
}

#[test]
fn the_sweep_after_a_build_runs_at_most_once_an_hour_and_only_with_the_key() {
    let build = Build::new("hourly");
    let tree = |keep_days| Tree {
        root: build.base.join("repo"),
        keep_days,
    };
    let dirs = [build.dir.clone(), build.dir.clone()];
    // Времена файлов — от настоящих часов: «сейчас» у finish не подставить.
    let make_old = |hash: &str| {
        let paths = unit(&build, hash, 0);
        let long_ago = UNIX_EPOCH + Duration::from_secs(1_000_000);
        for path in &paths {
            // Время и у файла внутри каталога: запись судится по самому новому времени в ней.
            for stamped in [path.clone(), path.join("inner")] {
                if let Ok(file) = File::open(stamped) {
                    file.set_modified(long_ago).expect("время");
                }
            }
        }
        paths
    };
    let first = make_old(OLD);
    finish(&dirs, &tree(None));
    assert_eq!(living(&first), 4, "ключа нет — чистки нет");
    assert!(!build.dir.join(used::JOURNAL_DIR).join(MARK).exists());
    finish(&dirs, &tree(Some(WINDOW)));
    assert_eq!(living(&first), 0, "ключ есть, отметки нет — чистка идёт");
    let second = make_old(YOUNG);
    finish(&dirs, &tree(Some(WINDOW)));
    assert_eq!(living(&second), 4, "не чаще раза в час");
    let mark = build.dir.join(used::JOURNAL_DIR).join(MARK);
    fs::write(&mark, format!("{}\n", now() - HOUR)).expect("отметка");
    finish(&dirs, &tree(Some(WINDOW)));
    assert_eq!(living(&second), 0, "прошёл час — снова");
    assert!(due(&build.dir, now() + HOUR));
    assert!(!due(&build.dir, now()));
}

#[test]
fn directories_with_a_journal_are_found_under_the_bases() {
    let build = Build::new("known");
    let gate = build.dir.join("gate");
    fs::create_dir_all(gate.join(used::JOURNAL_DIR)).expect("каталог");
    fs::write(gate.join(used::JOURNAL_DIR).join(used::JOURNAL_FILE), "").expect("журнал");
    fs::create_dir_all(build.dir.join("gate-tool")).expect("каталог без журнала");
    build.journal(&[]);
    let found = known_dirs(&[build.dir.clone(), build.dir.clone()]);
    assert_eq!(found, [build.dir.clone(), gate]);
}
