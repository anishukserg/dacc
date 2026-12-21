//! `cargo dacc init` (ADR-2026-075, работа w-project-init): запись и ответ. Отказы — в
//! `init_refusals.rs`, формы корневого манифеста — в `init_forms.rs`, весь путь до приземления на
//! настоящем проекте — в `init_e2e.rs`.
//!
//! Чего здесь нет: `cargo update` в конце запуска идёт без сети, и обновит ли он `Cargo.lock`,
//! зависит от кэша реестра, поэтому сценарии не судят о нём, кроме сценария, где cargo заменён
//! программой, которая отказывает, и сценария `--dry-run`, где крейты DACC подменены путевой
//! заменой, чтобы кэш не требовал опубликованной версии инструмента.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;
use crate::init_support;

use common::{Run, TempRepo};
use init_support::*;
use std::fs;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Версию фасада `init` берёт из того же источника, что сверка версии (`version::tool_version`),
/// а не из собственной константы: подмена версии инструмента в отладочной сборке (работа
/// w-tool-tree-compat) доходит до `dacc = "=…"`. Сверка и `init` не могут разойтись.
#[test]
fn init_pins_the_facade_to_the_one_source_of_the_tool_version() {
    let repo = project("init-tool-source");
    let run = repo.tool_env(
        &["init"],
        &[OFFLINE[0], ("DACC_TEST_TOOL_VERSION", "9.8.7")],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    let manifest = read(&repo, "doc/Cargo.toml");
    assert!(
        manifest.contains("[dependencies]\ndacc = \"=9.8.7\"\n"),
        "{manifest}"
    );
    assert!(
        manifest.contains("[build-dependencies]\ndacc = \"=9.8.7\"\n"),
        "{manifest}"
    );
}

/// Запуск `init` на проекте `name`: репозиторий, ответ и HEAD до запуска.
fn init_run(name: &str) -> (TempRepo, Run, String) {
    let repo = project(name);
    let head = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let run = init(&repo, &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run.verdict(), "INIT OK", "{}", run.output());
    (repo, run, head)
}

/// Запись: файлы реестра, корневой манифест и настройка.
#[test]
fn init_writes_the_registry() {
    let (repo, _run, head) = init_run("init-writes");

    assert_eq!(
        read(&repo, "Cargo.toml"),
        format!("{PACKAGE}\n[workspace]\nmembers = [\"doc\"]\n")
    );
    let manifest = read(&repo, "doc/Cargo.toml");
    assert!(
        manifest.contains(&format!("[dependencies]\ndacc = \"={VERSION}\"\n")),
        "{manifest}"
    );
    assert!(
        manifest.contains(&format!("[build-dependencies]\ndacc = \"={VERSION}\"\n")),
        "{manifest}"
    );
    for layer in ["dacc-core", "dacc-work", "dacc-knowledge", "dacc-scan"] {
        assert!(!manifest.contains(layer), "{manifest}");
    }
    let (year, month, day) = today();
    let adr = read(&repo, &format!("doc/adr/adr-{year}-001.rs"));
    assert!(
        adr.contains(&format!("dacc::date!({year}, {month}, {day})")),
        "{adr}"
    );
    assert!(
        adr.contains("authors: nonempty_str![\"selftest\"]"),
        "{adr}"
    );
    let config = read(&repo, "dacc.toml");
    assert!(config.contains("doc = \"doc\"\n"), "{config}");
    assert!(config.contains("doctest_floor = \"0\"\n"), "{config}");
    assert!(
        config.contains(&format!("admission_approved_through = \"{head}\"\n")),
        "{config}"
    );
    for path in [
        "AGENTS.md",
        "doc/build.rs",
        "doc/lib.rs",
        "doc/taxonomy.rs",
        &format!("doc/rfc/rfc-{year}-001.rs"),
        "doc/thrust/t-adopt-dacc.rs",
        "doc/slice/s-adopt-dacc.rs",
        "doc/work/w-adopt-dacc.rs",
        "doc/admission/a-owner.rs",
    ] {
        assert!(repo.path(path).is_file(), "{path} не создан");
    }
    // Журнала, хуков и `.gitignore` команда не создаёт.
    assert!(!repo.path("doc/journal.toml").exists());
    assert!(!repo.path(".githooks").exists());
}

/// Ответ: реестр, дерево и команда приземления.
#[test]
fn init_names_the_next_command() {
    let (_repo, run, _head) = init_run("init-names");
    let out = &run.stdout;
    assert!(
        out.contains("registry: doc/ is a member of the workspace of Cargo.toml"),
        "{out}"
    );
    assert!(
        out.contains("└── doc\n") || out.contains("├── doc\n"),
        "{out}"
    );
    assert!(out.contains("note: the landing runs the full gate tier, which needs rust-version in Cargo.toml and deny.toml"), "{out}");
    assert!(
        out.contains("adding deny.toml after the first commit is a loosening (a `Dacc-Loosen` trailer, and the landing needs the loosen right)"),
        "{out}"
    );
    let land = out
        .lines()
        .find(|line| line.trim_start().starts_with("DACC_EXECUTOR="))
        .expect("команда приземления напечатана")
        .trim();
    assert!(
        land.starts_with(
            "DACC_EXECUTOR=a-owner cargo dacc work done w-adopt-dacc -m '[CHORE](core): "
        ),
        "{land}"
    );
    assert!(land.contains("--trailer 'Dacc-Loosen: "), "{land}");
    assert!(land.contains(" -- Cargo.toml "), "{land}");
    assert!(land.ends_with(" dacc.toml AGENTS.md doc"), "{land}");
    assert!(out.contains("\n  cargo dacc hooks install\n"), "{out}");
}

/// Автор — `user.name`, и строка в записях экранируется: кавычка и обратная косая черта не
/// выходят из литерала.
#[test]
fn the_author_comes_from_git_and_is_escaped() {
    let repo = project("init-author");
    repo.git(&["config", "user.name", "Ann \"A\" \\ Smith"]);
    let run = init(&repo, &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    let (year, _, _) = today();
    for path in [
        format!("doc/adr/adr-{year}-001.rs"),
        format!("doc/rfc/rfc-{year}-001.rs"),
        "doc/admission/a-owner.rs".to_owned(),
    ] {
        let text = read(&repo, &path);
        assert!(text.contains(r#""Ann \"A\" \\ Smith""#), "{path}:\n{text}");
    }
}

/// Машинный ответ: последняя строка — исход, в данных — пути и команда, а `next` — приземление.
#[test]
fn the_machine_answer_names_the_paths_and_the_next_command() {
    let repo = project("init-json");
    let run = init(&repo, &["--format", "json"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let outcome = common::json::parse(run.stdout.lines().last().unwrap());
    assert_eq!(outcome.get("command").text(), "init");
    assert!(outcome.get("ok").flag());
    let paths = paths_of(&run);
    assert!(
        paths.changed.contains(&"Cargo.toml".to_owned()),
        "{:?}",
        paths.changed
    );
    assert!(
        paths.created.contains(&"dacc.toml".to_owned()),
        "{:?}",
        paths.created
    );
    assert!(
        paths.created.contains(&"doc/lib.rs".to_owned()),
        "{:?}",
        paths.created
    );
    assert_eq!(outcome.get("next").text(), paths.land);
    assert!(paths
        .land
        .starts_with("DACC_EXECUTOR=a-owner cargo dacc work done w-adopt-dacc"));
    assert_eq!(
        outcome.get("data").get("init").get("hooks").text(),
        "cargo dacc hooks install"
    );
    assert!(!outcome.get("data").get("init").get("dry_run").flag());
}

/// `--dry-run` называет те же пути, что настоящий запуск, и не пишет ничего: дерево то же.
/// Крейты DACC подменены путевой заменой: `Cargo.lock` пишется, только если `cargo update`
/// находит `dacc = "=<версия инструмента>"`, а версия свежего выпуска ещё не опубликована.
#[test]
fn dry_run_names_the_same_paths_and_writes_nothing() {
    let package = format!("{PACKAGE}{}", patch_table());
    let dry = project_with("init-dry", Some(&package));
    let before = snapshot(&dry);
    let named = init(&dry, &["--dry-run", "--format", "json"]);
    assert_eq!(named.code, 0, "{}", named.output());
    assert_untouched(&dry, &before, "--dry-run");
    assert!(!dry.path("Cargo.lock").exists());
    assert!(named.stdout.contains("dry run: "), "{}", named.stdout);
    assert!(
        named.verdict().contains("\"dry_run\":true") || named.stdout.contains("INIT OK (dry run)")
    );

    let real = project_with("init-dry-real", Some(&package));
    let written = init(&real, &["--format", "json"]);
    assert_eq!(written.code, 0, "{}", written.output());
    let (dry_paths, real_paths) = (paths_of(&named), paths_of(&written));
    let all = |paths: &Paths| {
        let mut all: Vec<String> = paths
            .created
            .iter()
            .chain(&paths.changed)
            .cloned()
            .collect();
        all.sort();
        all
    };
    assert_eq!(all(&dry_paths), all(&real_paths));
    assert_eq!(dry_paths.land, real_paths.land);
    for path in all(&real_paths) {
        if path != "Cargo.lock" {
            assert!(real.path(&path).exists(), "{path}");
        }
    }
}

/// Неверные аргументы: неизвестный флаг, `--doc` без значения и негодное имя каталога.
#[test]
fn bad_arguments_are_refused_before_anything_is_written() {
    let repo = project("init-arguments");
    let before = snapshot(&repo);
    for words in [
        vec!["--bogus"],
        vec!["--doc"],
        vec!["--doc", "../out"],
        vec!["--doc", "a b"],
    ] {
        let run = init(&repo, &words);
        assert_eq!(run.code, 2, "{words:?}: {}", run.output());
        assert!(
            run.verdict().starts_with("INIT REFUSED: "),
            "{words:?}: {}",
            run.output()
        );
        assert_untouched(&repo, &before, &format!("{words:?}"));
    }
}

/// Реестр нового проекта не заводит журнал и не просит заглушек каталогов: `git status` называет
/// только файлы, а каталогов без записей (obligation, limitation, …) в дереве нет.
#[test]
fn only_the_directories_with_records_exist() {
    let repo = project("init-dirs");
    let run = init(&repo, &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    let mut dirs: Vec<String> = fs::read_dir(repo.path("doc"))
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    dirs.sort();
    assert_eq!(dirs, ["admission", "adr", "rfc", "slice", "thrust", "work"]);
}

/// Решение о `Cargo.lock`. Версию дерева инструмент читает из записи `dacc-work` в `Cargo.lock`, а
/// у проекта до `init` её нет: сверка версии мер не имеет и не отказывает. Реестр заводит записи
/// в замок командой `cargo update --workspace` в конце запуска; если она не удалась (нет сети, нет
/// кэша), `init` не отказывает, а называет это замечанием: файлы записаны, замок прежний, `status`
/// чист, а путь замка остаётся в команде приземления.
#[test]
fn a_failed_lock_refresh_is_a_note_and_status_stays_clean() {
    let repo = project_with_lock("init-lock-failed");
    let lock = read(&repo, "Cargo.lock");
    let path = fake_program(
        &repo,
        "cargo",
        "echo 'error: no matching package named `dacc` found' >&2\nexit 101",
    );
    let run = repo.tool_env(&["init"], &[("PATH", &path)]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run.verdict(), "INIT OK", "{}", run.output());
    assert!(
        run.stdout.contains(
            "note: Cargo.lock is not refreshed (error: no matching package named `dacc` found)"
        ),
        "{}",
        run.stdout
    );
    assert_eq!(read(&repo, "Cargo.lock"), lock, "замок не тронут");
    assert_eq!(locked_dacc_work(&repo), None);
    assert!(printed(&run, "DACC_EXECUTOR=")
        .contains(" -- Cargo.toml Cargo.lock dacc.toml AGENTS.md doc"));
    assert!(repo.path("doc/lib.rs").is_file());
    let status = repo.tool(&["status"]);
    assert_eq!(status.code, 0, "{}", status.output());
    assert_eq!(status.verdict(), "STATUS OK (clean)", "{}", status.output());
    assert!(status.stdout.contains("stale: none"), "{}", status.stdout);
}

/// Команда работает из подкаталога дерева: корень — корень репозитория, пути — от него.
#[test]
fn init_runs_from_a_subdirectory_of_the_tree() {
    let repo = project("init-subdirectory");
    let before = snapshot(&repo);
    let run = common::tool_at(
        &repo.path("src"),
        &["init", "--dry-run", "--format", "json"],
        &OFFLINE,
    );
    assert_eq!(run.code, 0, "{}", run.output());
    let paths = paths_of(&run);
    assert!(
        paths.created.contains(&"dacc.toml".to_owned()),
        "{:?}",
        paths.created
    );
    assert!(
        paths.changed.contains(&"Cargo.toml".to_owned()),
        "{:?}",
        paths.changed
    );
    assert_untouched(&repo, &before, "--dry-run из подкаталога");
}

/// `Cargo.lock`, который git игнорирует, в команде приземления не назван: `git add` отказал бы
/// ему, и первое же приземление не состоялось бы. Это замечание о замке, а не о команде.
#[test]
fn an_ignored_lock_is_not_named_in_the_landing_command() {
    let repo = project("init-ignored-lock");
    repo.write(".gitignore", "/target\nCargo.lock\n");
    repo.git(&["commit", "-qam", "ignore the lock"]);
    let run = init(&repo, &["--dry-run", "--format", "json"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let land = paths_of(&run).land;
    assert!(
        land.ends_with(" -- Cargo.toml dacc.toml AGENTS.md doc"),
        "{land}"
    );
}

/// Замок, которого у проекта не было, назван созданным, а существующий — изменённым: так
/// называют пути и запуск, и `--dry-run`.
#[test]
fn the_lock_is_created_or_changed_by_whether_it_exists() {
    let without = project("init-lock-absent");
    let paths = paths_of(&init(&without, &["--dry-run", "--format", "json"]));
    assert!(
        paths.created.contains(&"Cargo.lock".to_owned()),
        "{:?}",
        paths.created
    );
    assert!(
        !paths.changed.contains(&"Cargo.lock".to_owned()),
        "{:?}",
        paths.changed
    );

    let with = project_with_lock("init-lock-present");
    let paths = paths_of(&init(&with, &["--dry-run", "--format", "json"]));
    assert!(
        paths.changed.contains(&"Cargo.lock".to_owned()),
        "{:?}",
        paths.changed
    );
    assert!(
        !paths.created.contains(&"Cargo.lock".to_owned()),
        "{:?}",
        paths.created
    );
}
