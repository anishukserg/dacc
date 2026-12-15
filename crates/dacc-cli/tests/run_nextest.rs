//! Глагол `nextest` команды `cargo dacc run` (решение 73, работа
//! w-digest-nextest) на подставном cargo: `cargo nextest run` с
//! `--cargo-message-format=json` сразу после `run`, без оболочки; другие
//! подкоманды nextest недоступны; без `cargo-nextest` отказ своим кодом и
//! кодом выхода 2; аргументы, что подменяют, что исполняется или как читается
//! вывод, отказывают до первого `--`; `tests_ran` и `no test ran` работают и
//! для nextest.
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]

mod common;

use common::fake_cargo::FakeCargo;
use common::json::parse;
use common::{Run, TempRepo};
use std::fs;

fn setup(name: &str) -> (TempRepo, FakeCargo) {
    let repo = TempRepo::new(name);
    let fake = FakeCargo::new(&repo);
    fake.install_nextest();
    (repo, fake)
}

/// Прогон с PATH из одного подставного каталога: тест не зависит от
/// `cargo-nextest` на машине.
fn run(
    repo: &TempRepo,
    fake: &FakeCargo,
    args: &[&str],
    mode: &str,
    extra: &[(&str, &str)],
) -> Run {
    let path = fake.only_path();
    let mut env = vec![("PATH", path.as_str())];
    env.extend_from_slice(extra);
    fake.tool(&repo.root, args, mode, &env)
}

#[test]
fn cargo_gets_nextest_run_and_the_json_format_before_the_users_words() {
    let (repo, fake) = setup("run-nx-argv");
    let run = run(
        &repo,
        &fake,
        &[
            "run",
            "nextest",
            "-p",
            "a b",
            "$(touch pwned)",
            "--profile",
            "quiet",
            "--",
            "--nocapture",
        ],
        "ok",
        &[],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run.verdict(), "RUN OK nextest", "{}", run.output());
    assert_eq!(
        fake.args(),
        [
            "nextest",
            "run",
            "--cargo-message-format=json",
            "-p",
            "a b",
            "$(touch pwned)",
            "--profile",
            "quiet",
            "--",
            "--nocapture",
        ]
    );
    assert!(!repo.path("pwned").exists());
    // Журнал назван по глаголу и назван в ответе.
    let logs = fake.logs();
    assert_eq!(logs.len(), 1, "{logs:?}");
    let name = logs[0].file_name().and_then(|n| n.to_str()).unwrap_or("");
    assert!(
        name.starts_with("nextest-") && name.ends_with(".log"),
        "{name}"
    );
}

#[test]
fn no_other_nextest_subcommand_is_reachable_the_next_word_is_always_run() {
    let (repo, fake) = setup("run-nx-subcommands");
    // Слово после глагола — фильтр имён тестов, а не подкоманда nextest.
    for word in [
        "list",
        "archive",
        "show-config",
        "self",
        "help",
        "run",
        "--version",
    ] {
        let run = run(&repo, &fake, &["run", "nextest", word], "ok", &[]);
        assert_eq!(run.code, 0, "{word}: {}", run.output());
        assert_eq!(
            fake.args(),
            ["nextest", "run", "--cargo-message-format=json", word],
            "{word}"
        );
    }
}

#[test]
fn without_cargo_nextest_the_runner_refuses_with_its_own_code_and_a_fix() {
    let repo = TempRepo::new("run-nx-missing");
    let fake = FakeCargo::new(&repo);
    // Подставного cargo-nextest нет, PATH — только подставной каталог.
    let run = run(&repo, &fake, &["run", "nextest"], "ok", &[]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.stdout.contains("run-nextest-missing"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("cargo-nextest"), "{}", run.output());
    assert!(
        run.stdout
            .contains("fix: cargo install --locked cargo-nextest"),
        "{}",
        run.output()
    );
    assert!(run.verdict().starts_with("RUN REFUSED"), "{}", run.output());
    // Отказ до запуска: ни cargo metadata, ни cargo, ни журнала.
    assert!(fake.record().is_empty() && fake.metadata_args().is_empty());
    assert!(fake.logs().is_empty());

    let json = run_json(&repo, &fake);
    assert_eq!(json.get("code").text(), "run-nextest-missing");
    assert!(!json.get("ok").flag());

    // Другие глаголы cargo-nextest не требуют.
    let check = run_check(&repo, &fake);
    assert_eq!(check.code, 0, "{}", check.output());
}

fn run_json(repo: &TempRepo, fake: &FakeCargo) -> common::json::Json {
    let run = run(
        repo,
        fake,
        &["run", "nextest", "--format", "json"],
        "ok",
        &[],
    );
    assert_eq!(run.code, 2, "{}", run.output());
    parse(run.verdict())
}

fn run_check(repo: &TempRepo, fake: &FakeCargo) -> Run {
    run(repo, fake, &["run", "check"], "ok", &[])
}

#[test]
fn arguments_that_change_what_nextest_runs_or_how_its_output_reads_are_refused() {
    let (repo, fake) = setup("run-nx-refused");
    let cases: [(&[&str], &str); 17] = [
        (
            &["--cargo-message-format=short"],
            "--cargo-message-format=short",
        ),
        (
            &["--cargo-message-format", "human"],
            "--cargo-message-format",
        ),
        (&["--message-format", "libtest-json"], "--message-format"),
        (&["--config-file", "x.toml"], "--config-file"),
        (&["--config-file=x.toml"], "--config-file=x.toml"),
        (
            &["--tool-config-file", "t:/abs/x.toml"],
            "--tool-config-file",
        ),
        (
            &["--tool-config-file=t:/abs/x.toml"],
            "--tool-config-file=t:/abs/x.toml",
        ),
        (&["--archive-file", "a.tar.zst"], "--archive-file"),
        (&["--archive-file=a.tar.zst"], "--archive-file=a.tar.zst"),
        (&["--binaries-metadata", "b.json"], "--binaries-metadata"),
        (
            &["--binaries-metadata=b.json"],
            "--binaries-metadata=b.json",
        ),
        (&["--cargo-metadata=c.json"], "--cargo-metadata=c.json"),
        (&["--debugger", "rust-gdb --args"], "--debugger"),
        (&["--debugger=rust-gdb"], "--debugger=rust-gdb"),
        (&["--tracer", "strace -tt"], "--tracer"),
        (&["--config", "build.jobs=1"], "--config"),
        (&["-Zunstable-options"], "-Zunstable-options"),
    ];
    for (words, named) in cases {
        let mut args = vec!["run", "nextest"];
        args.extend_from_slice(words);
        let run = run(&repo, &fake, &args, "ok", &[]);
        assert_eq!(run.code, 2, "{words:?}: {}", run.output());
        assert!(
            run.stdout.contains("run-arg-refused"),
            "{words:?}: {}",
            run.output()
        );
        assert!(run.stdout.contains(named), "{words:?}: {}", run.output());
        assert!(
            run.verdict().starts_with("RUN REFUSED"),
            "{words:?}: {}",
            run.output()
        );
        assert!(fake.record().is_empty(), "{words:?}: cargo запускался");
        assert!(fake.logs().is_empty(), "{words:?}: журнал создан");
    }
}

#[test]
fn ordinary_nextest_arguments_and_everything_after_the_dashes_reach_nextest() {
    let (repo, fake) = setup("run-nx-allowed");
    let allowed: [&[&str]; 14] = [
        &["--profile", "quiet"],
        &["-P", "quiet"],
        &["--no-fail-fast", "--retries", "2", "-j1"],
        &["--status-level", "fail", "--final-status-level", "fail"],
        &["--failure-output", "final", "--success-output", "immediate"],
        &["-E", "test(heavy) | package(a)"],
        &["--no-capture", "--no-output-indent"],
        &["--user-config-file", "none"],
        &["--workspace", "--exclude", "x", "--all-targets"],
        &["--cargo-quiet", "--cargo-verbose", "--color", "always"],
        &["--target-dir", "other", "--manifest-path", "Cargo.toml"],
        &["--no-run"],
        // После `--` аргументы идут как есть и не проверяются.
        &["--", "--debugger", "gdb", "--config-file", "x"],
        &["a_filter", "--", "--ignored"],
    ];
    for words in allowed {
        let mut args = vec!["run", "nextest"];
        args.extend_from_slice(words);
        let run = run(&repo, &fake, &args, "ok", &[]);
        assert_eq!(run.code, 0, "{words:?}: {}", run.output());
        let mut want = vec!["nextest", "run", "--cargo-message-format=json"];
        want.extend_from_slice(words);
        assert_eq!(fake.args(), want, "{words:?}");
    }
}

#[test]
fn the_nextest_only_refusals_do_not_reach_the_other_verbs() {
    let (repo, fake) = setup("run-nx-other-verbs");
    // Слово чужого глагола cargo разберёт сам; раннер не отказывает за nextest.
    let run = run(
        &repo,
        &fake,
        &["run", "test", "--debugger", "x", "--tracer=y"],
        "ok",
        &[],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        fake.args(),
        [
            "test",
            "--message-format=json",
            "--debugger",
            "x",
            "--tracer=y"
        ]
    );
}

const GREEN: &str = r"────────────
 Nextest run ID e064f07a-fb0d-4ac9-897e-c736dbc0ce50 with nextest profile: default
    Starting 3 tests across 2 binaries (1 test skipped)
        PASS [   0.015s] (1/3) probe tests::passes
        PASS [   0.013s] (2/3) probe tests::passes_two
        PASS [   0.010s] (3/3) probe::it it_passes
────────────
     Summary [   0.025s] 3 tests run: 3 passed, 1 skipped
";

const FAILED: &str = r"────────────
 Nextest run ID e064f07a-fb0d-4ac9-897e-c736dbc0ce50 with nextest profile: default
    Starting 2 tests across 1 binary
        FAIL [   0.014s] (1/2) probe tests::boom
  stdout ───

    running 1 test

  stderr ───

    thread 'tests::boom' (1) panicked at src/lib.rs:11:25:
    deliberate mismatch

        PASS [   0.015s] (2/2) probe tests::passes
────────────
     Summary [   0.025s] 2 tests run: 1 passed, 1 failed, 0 skipped
        FAIL [   0.014s] (1/2) probe tests::boom
error: test run failed
";

const SKIPPED_ONLY: &str = r"    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.02s
────────────
 Nextest run ID c44c0816-3292-40fc-b4f3-3f6f693bd7e6 with nextest profile: default
    Starting 0 tests across 2 binaries (16 tests skipped)
────────────
     Summary [   0.000s] 0 tests run: 0 passed, 16 skipped
";

fn emit(repo: &TempRepo, fake: &FakeCargo, text: &str, exit: &str, extra: &[&str]) -> Run {
    repo.write("nextest.out", text);
    let out = repo.path("nextest.out").display().to_string();
    let mut args = vec!["run", "nextest"];
    args.extend_from_slice(extra);
    run(
        repo,
        fake,
        &args,
        "emit",
        &[("FAKE_OUTPUT", out.as_str()), ("FAKE_EXIT", exit)],
    )
}

#[test]
fn a_nextest_run_counts_its_tests_and_an_empty_one_says_no_test_ran() {
    let (repo, fake) = setup("run-nx-counts");
    let ran = emit(&repo, &fake, GREEN, "0", &[]);
    assert_eq!(ran.code, 0, "{}", ran.output());
    assert!(
        ran.stdout.contains("passed 3, skipped 1, suppressed "),
        "{}",
        ran.output()
    );
    assert!(!ran.stdout.contains("no test ran"), "{}", ran.output());
    assert_eq!(ran.verdict(), "RUN OK nextest", "{}", ran.output());

    // Фильтр без совпадений при `--no-tests pass`: всё пропущено, ничего не шло.
    let skipped = emit(&repo, &fake, SKIPPED_ONLY, "0", &["--no-tests", "pass"]);
    assert_eq!(skipped.code, 0, "{}", skipped.output());
    assert!(
        skipped.stdout.contains("no test ran, suppressed "),
        "{}",
        skipped.output()
    );
    assert!(!skipped.stdout.contains("passed 0"), "{}", skipped.output());

    // `--no-run`: nextest не печатает ничего о тестах.
    let none = emit(
        &repo,
        &fake,
        "    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.01s\n",
        "0",
        &["--no-run"],
    );
    assert_eq!(none.code, 0, "{}", none.output());
    assert!(
        none.stdout.contains("no test ran, suppressed "),
        "{}",
        none.output()
    );
}

#[test]
fn tests_ran_is_in_the_machine_form_for_nextest_too() {
    let (repo, fake) = setup("run-nx-tests-ran");
    let mut tests_ran = Vec::new();
    for text in [GREEN, SKIPPED_ONLY] {
        repo.write("nextest.out", text);
        let out = repo.path("nextest.out").display().to_string();
        let run = run(
            &repo,
            &fake,
            &["run", "nextest", "--format", "json"],
            "emit",
            &[("FAKE_OUTPUT", out.as_str())],
        );
        assert_eq!(run.code, 0, "{}", run.output());
        let data = parse(run.verdict());
        let data = data.get("data");
        assert_eq!(data.get("verb").text(), "nextest");
        tests_ran.push(data.get("tests_ran").flag());
    }
    assert_eq!(tests_ran, [true, false]);
}

#[test]
fn a_failed_nextest_run_names_the_test_and_follows_the_exit_code_of_cargo() {
    let (repo, fake) = setup("run-nx-failed");
    let run = emit(&repo, &fake, FAILED, "100", &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("failed probe tests::boom at src/lib.rs:11:25 — deliberate mismatch\n"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("passed 1, skipped 0, suppressed "),
        "{}",
        run.output()
    );
    assert_eq!(
        run.verdict(),
        "RUN FAILED nextest (cargo code 100)",
        "{}",
        run.output()
    );
    assert!(fs::read_to_string(&fake.logs()[0])
        .expect("журнал")
        .contains("tests::boom"));
}
