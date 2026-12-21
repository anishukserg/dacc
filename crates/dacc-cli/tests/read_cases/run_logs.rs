//! Журналы команды `cargo dacc run` (решение 73, работа w-dacc-run): журнал
//! лежит в `<target_directory>/dacc-run/`, каталог сборки называет cargo — а не
//! жёсткий `target/` —, каталог хранит не больше двадцати журналов формы
//! `<глагол>-<мс>-<pid>.log`, чужие файлы целы, параллельные прогоны не
//! перетирают друг друга.
#![expect(clippy::indexing_slicing, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;

use common::fake_cargo::FakeCargo;
use common::{tool_at, TempRepo};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn probe(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo
}

/// Журналы прогонов в каталоге: имена файлов формы `<глагол>-<мс>-<pid>.log`.
fn run_logs(dir: &Path) -> BTreeSet<String> {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| entry.path().is_file())
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .filter(|name| {
                    let parts: Vec<&str> = name
                        .strip_suffix(".log")
                        .unwrap_or("")
                        .splitn(3, '-')
                        .collect();
                    parts.len() == 3
                        && ["test", "clippy", "check", "build", "doc"].contains(&parts[0])
                        && parts[1..].iter().all(|part| {
                            !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())
                        })
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn the_build_target_dir_of_the_project_holds_the_log() {
    let repo = probe("run-logs-config-target");
    // У пилота A каталог сборки назван не `target/`: жёсткий `target/` промахнулся бы.
    repo.write(
        ".cargo/config.toml",
        "[build]\ntarget-dir = \"custom-target\"\n",
    );
    let run = tool_at(&repo.root, &["run", "check"], &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run_logs(&repo.path("custom-target/dacc-run")).len(), 1);
    assert!(
        !repo.path("target").exists(),
        "журнал лёг в жёсткий target/"
    );
    assert!(
        run.stdout.contains(&format!(
            "source: {}",
            repo.path("custom-target/dacc-run").display()
        )),
        "{}",
        run.output()
    );
}

#[test]
fn the_target_directory_of_the_environment_is_respected() {
    let repo = probe("run-logs-env-target");
    let target = repo.beside("env-target");
    let run = tool_at(
        &repo.root,
        &["run", "check"],
        &[("CARGO_TARGET_DIR", &target.display().to_string())],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run_logs(&target.join("dacc-run")).len(), 1);
    assert!(!repo.path("target").exists());
}

#[test]
fn the_manifest_path_of_the_user_picks_the_tree_that_names_the_target() {
    let repo = TempRepo::new("run-logs-manifest-path");
    for (path, text) in common::minimal_crate_files() {
        repo.write(&format!("inner/{path}"), text);
    }
    // Тулчейн берётся из каталога вызова, а не из каталога манифеста: пин нужен
    // и в корне сценария.
    repo.write(
        "rust-toolchain.toml",
        &format!("[toolchain]\nchannel = \"{}\"\n", common::PROBE_RUST),
    );
    // В корне сценария Cargo.toml нет: без `--manifest-path` в metadata cargo
    // нашёл бы чужой манифест выше по дереву.
    let run = tool_at(
        &repo.root,
        &["run", "check", "--manifest-path", "inner/Cargo.toml"],
        &[],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run_logs(&repo.path("inner/target/dacc-run")).len(), 1);
}

#[test]
fn the_directory_keeps_twenty_run_logs_and_leaves_foreign_files_alone() {
    let repo = TempRepo::new("run-logs-rotation");
    let fake = FakeCargo::new(&repo);
    let dir = fake.target.join("dacc-run");
    fs::create_dir_all(&dir).expect("каталог журналов");
    // 25 старых журналов формы; числа переходят границу 999 -> 1000, чтобы
    // порядок по тексту имени отличался от порядка по времени.
    for stamp in 990..1015 {
        fs::write(dir.join(format!("test-{stamp}-7.log")), "old\n").expect("старый журнал");
    }
    // Не нашей формы: остаются как есть.
    let foreign = [
        "notes.log",
        "test-1-2.log.bak",
        "bench-5-5.log",
        "test-abc-1.log",
        "test-5.log",
        "check-5-5-5.log",
    ];
    for name in foreign {
        fs::write(dir.join(name), "foreign\n").expect("чужой файл");
    }
    fs::create_dir(dir.join("doc-3-3.log")).expect("каталог с именем журнала");
    let run = fake.tool(&repo.root, &["run", "check"], "ok", &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    let kept = run_logs(&dir);
    assert_eq!(kept.len(), 20, "{kept:?}");
    // Новый журнал среди них; из старых остались девятнадцать самых новых по
    // времени в имени.
    let old: BTreeSet<String> = (996..1015)
        .map(|stamp| format!("test-{stamp}-7.log"))
        .collect();
    let fresh: Vec<&String> = kept.iter().filter(|name| !old.contains(*name)).collect();
    assert_eq!(fresh.len(), 1, "{kept:?}");
    assert!(fresh[0].starts_with("check-"), "{fresh:?}");
    assert!(old.is_subset(&kept), "{kept:?}");
    for name in foreign {
        assert_eq!(fs::read_to_string(dir.join(name)).expect(name), "foreign\n");
    }
    assert!(dir.join("doc-3-3.log").is_dir());
}

#[test]
fn successive_and_parallel_runs_keep_every_log() {
    let repo = TempRepo::new("run-logs-parallel");
    let fake = FakeCargo::new(&repo);
    let (first, second) = std::thread::scope(|scope| {
        let one = scope.spawn(|| fake.tool(&repo.root, &["run", "test"], "slow", &[]));
        let two = scope.spawn(|| fake.tool(&repo.root, &["run", "test"], "slow", &[]));
        (one.join().expect("первый"), two.join().expect("второй"))
    });
    assert_eq!(first.code, 0, "{}", first.output());
    assert_eq!(second.code, 0, "{}", second.output());
    let after = fake.tool(&repo.root, &["run", "test"], "ok", &[]);
    assert_eq!(after.code, 0, "{}", after.output());
    let logs = fake.logs();
    assert_eq!(logs.len(), 3, "{logs:?}");
    for log in &logs {
        let text = fs::read_to_string(log).expect("журнал");
        assert!(text.contains("line to stdout"), "{}: {text}", log.display());
    }
    // Каждый прогон назвал свой журнал.
    let named: BTreeSet<String> = [&first, &second, &after]
        .iter()
        .map(|run| {
            run.stdout
                .lines()
                .find_map(|line| line.strip_prefix("source: "))
                .expect("source")
                .to_owned()
        })
        .collect();
    assert_eq!(named.len(), 3, "{named:?}");
}
