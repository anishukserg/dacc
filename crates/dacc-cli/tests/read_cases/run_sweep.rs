//! Журнал использования и чистка каталога сборки (работа w-build-dir-sweep, ADR-2026-086): `cargo dacc
//! run` дописывает хэши из JSON cargo в `dacc-sweep/used.tsv` и при заданном `sweep_keep_days` чистит
//! каталог; команда `cargo dacc sweep [--dry-run]` чистит сейчас. Подставной cargo печатает
//! артефакты; каталог сборки подставного cargo лежит рядом с репозиторием.

use crate::common;

use common::fake_cargo::{kill_group, FakeCargo};
use common::json::parse;
use common::{Run, TempRepo};
use std::fs;
use std::path::Path;

const USED: &str = "0123456789abcdef";
const OLD: &str = "fedcba9876543210";
const NEW: &str = "1111111111111111";

/// Сценарий: репозиторий, подставной cargo и каталог сборки с профилем `debug`.
struct Case {
    repo: TempRepo,
    fake: FakeCargo,
}

impl Case {
    /// Репозиторий с `dacc.toml` из `config`; cargo печатает артефакт хэша `USED` (свежий).
    fn new(name: &str, config: &str) -> Case {
        let repo = TempRepo::new(name);
        let fake = FakeCargo::new(&repo);
        repo.write("dacc.toml", config);
        let artifact = format!(
            "{{\"reason\":\"compiler-artifact\",\"filenames\":[\"{}/debug/deps/libsyn-{USED}.rmeta\"],\"fresh\":true}}\n{{\"reason\":\"build-finished\",\"success\":true}}\n",
            fake.target.display()
        );
        repo.write("cargo.out", &artifact);
        fake.seed_dir("debug/.fingerprint");
        fake.seed_dir("debug/deps");
        Case { repo, fake }
    }

    /// Запись `deps/lib<имя>-<хэш>.rmeta`; `old` — давно изменённая.
    fn dep(&self, name: &str, hash: &str, old: bool) -> std::path::PathBuf {
        self.fake
            .seed(&format!("debug/deps/lib{name}-{hash}.rmeta"), old)
    }

    fn run(&self, args: &[&str], exit: &str) -> Run {
        let out = self.repo.path("cargo.out").display().to_string();
        self.fake.tool(
            &self.repo.root,
            args,
            "emit",
            &[("FAKE_OUTPUT", out.as_str()), ("FAKE_EXIT", exit)],
        )
    }

    fn journal(&self) -> String {
        fs::read_to_string(self.fake.target.join("dacc-sweep/used.tsv")).unwrap_or_default()
    }
}

fn gone(path: &Path) -> bool {
    !path.exists()
}

#[test]
fn a_run_writes_the_journal_even_without_the_key_and_sweeps_nothing() {
    let case = Case::new("sweep-journal-only", "");
    let old = case.dep("old", OLD, true);
    let run = case.run(&["run", "check"], "0");
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run.verdict(), "RUN OK check", "{}", run.output());
    assert!(case.journal().starts_with(USED), "{}", case.journal());
    assert!(old.exists(), "ключа нет — чистки нет");
    assert!(!run.stderr.contains("sweep:"), "{}", run.stderr);
}

#[test]
fn with_the_key_a_run_removes_what_no_run_used_and_keeps_the_rest() {
    let case = Case::new("sweep-run-key", "sweep_keep_days = \"3\"\n");
    let old = case.dep("old", OLD, true);
    let used = case.dep("syn", USED, true);
    let fresh = case.dep("new", NEW, false);
    let run = case.run(&["run", "check"], "0");
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run.verdict(), "RUN OK check", "{}", run.output());
    assert!(gone(&old), "неиспользованное и старое удалено");
    assert!(
        used.exists(),
        "использованное сборкой остаётся при старом файле"
    );
    assert!(fresh.exists(), "неизвестное и молодое остаётся");
    assert!(
        run.stderr.contains("removed 1 entries"),
        "отчёт на stderr: {}",
        run.stderr
    );
}

#[test]
fn a_failed_build_still_sweeps_and_keeps_its_own_code_and_verdict() {
    let case = Case::new("sweep-run-failed", "sweep_keep_days = \"3\"\n");
    let old = case.dep("old", OLD, true);
    let run = case.run(&["run", "check"], "101");
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("RUN FAILED check"),
        "{}",
        run.output()
    );
    assert!(gone(&old));
}

#[test]
fn a_failure_of_the_sweep_changes_neither_the_verdict_nor_the_exit_code() {
    for (exit, code, verdict) in [
        ("0", 0, "RUN OK check"),
        ("101", 1, "RUN FAILED check (cargo code 101)"),
    ] {
        let case = Case::new(
            &format!("sweep-run-broken-{exit}"),
            "sweep_keep_days = \"3\"\n",
        );
        // Журнал не пишется (на месте каталога — файл), а чистить некого (профиль — ссылка).
        case.fake.seed("dacc-sweep", false);
        case.fake.remove("debug");
        let elsewhere = case.repo.beside("elsewhere");
        fs::create_dir_all(elsewhere.join(".fingerprint")).expect("каталог");
        case.fake.link("debug", &elsewhere);
        let run = case.run(&["run", "check"], exit);
        assert_eq!(run.code, code, "{}", run.output());
        assert_eq!(run.verdict(), verdict, "{}", run.output());
        assert!(
            run.stderr.contains("sweep: the usage journal"),
            "{}",
            run.stderr
        );
        assert!(run.stderr.contains("refused"), "{}", run.stderr);
    }
}

#[test]
fn the_sweep_command_is_off_without_the_key() {
    let case = Case::new("sweep-cmd-off", "");
    let run = case.run(&["sweep"], "0");
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict().starts_with("SWEEP REFUSED"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("[sweep-off]"), "{}", run.output());
}

#[test]
fn the_dry_run_lists_and_removes_nothing_and_the_real_run_removes_what_it_listed() {
    let case = Case::new("sweep-cmd-dry", "sweep_keep_days = \"3\"\n");
    // Журнал нужен команде: его заводит прогон без чистки (запись моложе окна).
    assert_eq!(case.run(&["run", "check"], "0").code, 0);
    let old = case.dep("old", OLD, true);
    case.fake.remove("dacc-sweep/swept");
    let dry = case.run(&["sweep", "--dry-run"], "0");
    assert_eq!(dry.code, 0, "{}", dry.output());
    assert!(old.exists(), "сухой прогон ничего не удаляет");
    assert!(
        dry.stdout.contains("would remove 1 entries"),
        "{}",
        dry.output()
    );
    assert!(
        dry.verdict()
            .starts_with("SWEEP OK (1 directory, dry run, would remove 1 entries"),
        "{}",
        dry.output()
    );
    assert!(
        !case.fake.target.join("dacc-sweep/swept").exists(),
        "сухой прогон отметки часа не ставит"
    );
    let real = case.run(&["sweep"], "0");
    assert_eq!(real.code, 0, "{}", real.output());
    assert!(gone(&old));
    assert!(
        real.stdout.contains("removed 1 entries"),
        "{}",
        real.output()
    );
}

#[test]
fn the_sweep_command_answers_in_json_with_every_directory() {
    let case = Case::new("sweep-cmd-json", "sweep_keep_days = \"3\"\n");
    assert_eq!(case.run(&["run", "check"], "0").code, 0);
    case.dep("old", OLD, true);
    let run = case.run(&["sweep", "--dry-run", "--format", "json"], "0");
    assert_eq!(run.code, 0, "{}", run.output());
    let outcome = parse(run.verdict());
    let data = outcome.get("data").get("sweep");
    assert_eq!(data.get("schema").text(), "dacc-sweep");
    assert!(data.get("dry_run").flag());
    assert_eq!(data.get("keep_days").number(), Some(3));
    assert_eq!(data.get("removed").number(), Some(1));
    assert_eq!(data.get("refused").number(), Some(0));
    let dirs = data.get("dirs").list();
    assert_eq!(dirs.len(), 1, "{}", run.stdout);
    assert_eq!(
        dirs[0].get("profiles").list()[0].get("name").text(),
        "debug"
    );
}

#[test]
fn a_refused_directory_fails_the_command_with_the_code_and_removes_nothing_else() {
    let case = Case::new("sweep-cmd-refused", "sweep_keep_days = \"3\"\n");
    assert_eq!(case.run(&["run", "check"], "0").code, 0);
    let old = case.dep("old", OLD, true);
    // Второй каталог с журналом, но без профиля: он отказан, прочие чистятся.
    case.repo.write("target/gate/dacc-sweep/used.tsv", "");
    let run = case.run(&["sweep"], "0");
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("SWEEP REFUSED"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("[sweep-refused]"), "{}", run.output());
    assert!(run.stdout.contains("refused: "), "{}", run.output());
    assert!(gone(&old), "отказ одного каталога не мешает другому");
}

/// Ждёт, пока подставной cargo последнего `run` заработает: его строка попала в журнал прогона. Замок
/// каталога сборки взят до запуска cargo, так что к этому часу он держится.
fn wait_until_cargo_runs(case: &Case) {
    let runs = || {
        let log = case.fake.logs().last().map(fs::read_to_string);
        log.is_some_and(|text| text.is_ok_and(|text| text.contains("line to stdout")))
    };
    for _ in 0..200 {
        if runs() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    assert!(runs(), "подставной cargo не заработал");
}

#[test]
fn a_sweep_beside_a_running_build_skips_the_directory_names_why_and_sets_no_mark() {
    let case = Case::new("sweep-cmd-busy", "sweep_keep_days = \"3\"\n");
    assert_eq!(case.run(&["run", "check"], "0").code, 0);
    let old = case.dep("old", OLD, true);
    case.fake.remove("dacc-sweep/swept");
    // Соседний прогон: cargo «собирает» (стоит), пока идёт чистка.
    let mut build = case.fake.spawn(&case.repo.root, &["run", "check"], "hang");
    wait_until_cargo_runs(&case);
    let busy = case.run(&["sweep"], "0");
    let marked = case.fake.target.join("dacc-sweep/swept").exists();
    let survived = old.exists();
    kill_group(&mut build);
    assert_eq!(busy.code, 0, "{}", busy.output());
    assert!(
        busy.stdout.contains("skipped (dacc build in progress)"),
        "{}",
        busy.output()
    );
    assert!(survived, "каталог занят — записи на месте");
    assert!(!marked, "после пропуска отметки часа нет");
    // Прогон умер, замок отпущен: чистка идёт.
    let after = case.run(&["sweep"], "0");
    assert!(
        after.stdout.contains("removed 1 entries"),
        "{}",
        after.output()
    );
    assert!(gone(&old));
}

#[test]
fn a_run_does_not_hold_its_own_lock_while_it_sweeps() {
    let case = Case::new("sweep-run-own-lock", "sweep_keep_days = \"3\"\n");
    let old = case.dep("old", OLD, true);
    let run = case.run(&["run", "check"], "0");
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(gone(&old), "общий замок отпущен до чистки того же прогона");
    assert!(!run.stderr.contains("in progress"), "{}", run.stderr);
}

#[test]
fn a_build_directory_that_is_a_link_is_refused_once_an_hour_and_the_command_says_so() {
    let case = Case::new("sweep-link", "sweep_keep_days = \"3\"\n");
    let real = case.repo.beside("fake-real");
    fs::rename(&case.fake.target, &real).expect("перенос каталога");
    std::os::unix::fs::symlink(&real, &case.fake.target).expect("ссылка");
    let first = case.run(&["run", "check"], "0");
    assert_eq!(first.code, 0, "{}", first.output());
    assert!(
        first.stderr.contains("refused") && first.stderr.contains("symbolic link"),
        "{}",
        first.stderr
    );
    let second = case.run(&["run", "check"], "0");
    assert_eq!(second.code, 0, "{}", second.output());
    assert!(
        !second.stderr.contains("sweep:"),
        "строка отказа раз в час: {}",
        second.stderr
    );
    let command = case.run(&["sweep"], "0");
    assert_eq!(command.code, 1, "{}", command.output());
    assert!(
        command.verdict().starts_with("SWEEP REFUSED"),
        "{}",
        command.output()
    );
    assert!(
        command.stdout.contains("symbolic link"),
        "{}",
        command.output()
    );
    assert!(
        !command.stdout.contains("0 directories"),
        "{}",
        command.output()
    );
}
