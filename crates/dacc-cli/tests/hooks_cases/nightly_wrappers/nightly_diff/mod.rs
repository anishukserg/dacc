//! Режим `diff <max>` обёртки `tools/nightly/mutants` (работа w-mutants-in-diff, ADR-2026-084):
//! база — последний коммит первой родительской линии старше 24 ч, дифф файлом в каталоге
//! результата, выборка при числе мутантов больше `<max>`, пустой дифф. Дерево сценария —
//! настоящий git-репозиторий с датами коммитов, `cargo` — подставной (`--list` печатает
//! FAKE_LIST строк).

use super::nightly_support::{last_line, now_secs, Case, MUTANTS};
use std::fs;

/// git в дереве сценария: даты автора и коммитчика — `hours_ago` часов назад, настройки
/// пользователя и системы не читаются.
fn run_git(case: &Case, args: &[&str], hours_ago: u64) -> String {
    let when = format!(
        "{} +0000",
        now_secs().saturating_sub(hours_ago.saturating_mul(3600))
    );
    let env = [
        ("GIT_AUTHOR_DATE", when.as_str()),
        ("GIT_COMMITTER_DATE", when.as_str()),
        ("GIT_AUTHOR_NAME", "t"),
        ("GIT_AUTHOR_EMAIL", "t@t"),
        ("GIT_COMMITTER_NAME", "t"),
        ("GIT_COMMITTER_EMAIL", "t@t"),
        ("GIT_CONFIG_GLOBAL", "/dev/null"),
        ("GIT_CONFIG_NOSYSTEM", "1"),
    ];
    let output = case
        .command("git", args, &env)
        .output()
        .expect("git не запущен");
    assert!(output.status.success(), "git {args:?}: {output:?}");
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

fn commit_file(case: &Case, hours_ago: u64, file: &str) {
    fs::write(
        case.tree().join(file),
        format!("fn f() {{ /* {file} */ }}\n"),
    )
    .expect("файл");
    run_git(case, &["add", file], hours_ago);
    run_git(case, &["commit", "-q", "-m", file], hours_ago);
}

/// Дерево с историей: `(возраст в часах, файл)`, от старого к новому.
fn case_with_history(name: &str, history: &[(u64, &str)]) -> Case {
    let case = Case::new(name);
    run_git(&case, &["init", "-q", "-b", "main"], 0);
    for (hours_ago, file) in history {
        commit_file(&case, *hours_ago, file);
    }
    case
}

/// Дифф дня: режим пишет в подкаталог `diff` каталога результата (`DACC_NIGHTLY_OUT` сценария —
/// `out`), чтобы не вытеснять `mutants.out` шарда той же ночи.
const DIFF_DIR: &str = "out/diff";
const DIFF_FILE: &str = "out/diff/diff-of-the-day.diff";

/// Настройки пользователя, которые испортили бы дифф, если снять защиты обёртки: пути без
/// префиксов, цвет всегда, внешняя программа диффа (`false` падает).
const HOSTILE_GIT_CONFIG: &str =
    "[diff]\n\tnoprefix = true\n\texternal = false\n[color]\n\tui = always\n";

/// Обёртка в режиме diff с враждебными настройками git пользователя.
fn run_diff(case: &Case, args: &[&str], env: &[(&str, &str)]) -> (i32, String, String) {
    let config = case.dir.join("hostile-gitconfig");
    fs::write(&config, HOSTILE_GIT_CONFIG).expect("настройки git");
    let config = config.display().to_string();
    let mut all = env.to_vec();
    all.push(("GIT_CONFIG_GLOBAL", config.as_str()));
    case.run(MUTANTS, args, &all)
}

/// Значение `--in-diff` в аргументах cargo mutants — дифф дня в каталоге результата.
fn assert_in_diff(case: &Case, argv: &[String]) {
    let value = argv
        .iter()
        .skip_while(|a| *a != "--in-diff")
        .nth(1)
        .expect("значение --in-diff");
    assert_eq!(
        value,
        &case.dir.join(DIFF_FILE).display().to_string(),
        "{argv:?}"
    );
}

/// Результат прошлой ночи режима: `mutants.out` в подкаталоге diff. Возвращает его путь.
fn leave_last_night_result(case: &Case) -> std::path::PathBuf {
    let result = case.dir.join(DIFF_DIR).join("mutants.out");
    fs::create_dir_all(&result).expect("каталог результата");
    fs::write(result.join("missed.txt"), "m0\n").expect("результат прошлой ночи");
    result
}

fn diff_run(case: &Case, max: &str, list: &str) -> (i32, String) {
    let (code, stdout, _) = run_diff(case, &["diff", max], &[("FAKE_LIST", list)]);
    (code, stdout)
}

const FOUR_DAYS: [(u64, &str); 4] = [(72, "a.rs"), (30, "b.rs"), (10, "c.rs"), (1, "d.rs")];

#[test]
fn the_base_is_the_last_commit_older_than_24_hours_and_the_diff_is_kept() {
    let case = case_with_history("diff-base", &FOUR_DAYS);
    let (code, stdout) = diff_run(&case, "10", "5");
    assert_eq!(code, 0, "{stdout}");
    let diff = fs::read_to_string(case.dir.join(DIFF_FILE)).expect("дифф дня");
    assert!(diff.contains("b/c.rs") && diff.contains("b/d.rs"), "{diff}");
    assert!(
        !diff.contains("a.rs") && !diff.contains("b.rs"),
        "в диф попал коммит старше базы: {diff}"
    );
    assert!(!diff.contains('\u{1b}'), "дифф окрашен: {diff:?}");
    let base = run_git(&case, &["rev-parse", "HEAD~2"], 0);
    assert!(stdout.contains(&format!("from {base}:")), "{stdout}");
    let argv = case
        .argv("mutants-list")
        .expect("cargo mutants --list не вызван");
    assert_in_diff(&case, &argv);
    for word in ["--workspace", "--list"] {
        assert!(argv.iter().any(|a| a == word), "нет {word} в {argv:?}");
    }
}

#[test]
fn the_window_is_24_hours_not_a_few_hours_more_or_less() {
    // Коммит 25 ч назад — база, коммит 23 ч назад — уже день. Окно в 28 ч взяло бы базой a.rs,
    // окно в 22 ч — c.rs.
    let case = case_with_history(
        "diff-window",
        &[(50, "a.rs"), (25, "b.rs"), (23, "c.rs"), (1, "d.rs")],
    );
    let (code, stdout, _) = run_diff(&case, &["diff", "10"], &[("FAKE_LIST", "3")]);
    assert_eq!(code, 0, "{stdout}");
    let diff = fs::read_to_string(case.dir.join(DIFF_FILE)).expect("дифф дня");
    assert!(diff.contains("b/c.rs") && diff.contains("b/d.rs"), "{diff}");
    assert!(
        !diff.contains("a.rs") && !diff.contains("b/b.rs"),
        "окно не 24 ч: {diff}"
    );
    let base = run_git(&case, &["rev-parse", "HEAD~2"], 0);
    assert!(stdout.contains(&format!("from {base}:")), "{stdout}");
}

#[test]
fn the_files_of_the_last_night_do_not_outlive_an_empty_diff() {
    let case = case_with_history("diff-stale", &[(72, "a.rs"), (1, "notes.md")]);
    fs::create_dir_all(case.dir.join(DIFF_DIR)).expect("каталог");
    let stale = case.dir.join(DIFF_DIR).join("diff-of-the-day.mutants");
    fs::write(&stale, "m0\n").expect("список прошлой ночи");
    let last_result = leave_last_night_result(&case);
    let (code, stdout, _) = run_diff(&case, &["diff", "10"], &[]);
    assert_eq!(code, 0, "{stdout}");
    assert_eq!(last_line(&stdout), "mutants: diff of the day is empty");
    assert!(!stale.exists(), "список прошлой ночи остался");
    assert!(!last_result.exists(), "результат прошлой ночи остался");
    let diff = fs::read_to_string(case.dir.join(DIFF_FILE)).expect("дифф дня");
    assert!(diff.is_empty(), "{diff}");
}

#[test]
fn only_rust_files_are_in_the_diff() {
    let case = case_with_history(
        "diff-rs-only",
        &[(72, "a.rs"), (10, "notes.md"), (1, "c.rs")],
    );
    let (code, stdout) = diff_run(&case, "10", "3");
    assert_eq!(code, 0, "{stdout}");
    let diff = fs::read_to_string(case.dir.join(DIFF_FILE)).expect("дифф дня");
    assert!(
        diff.contains("b/c.rs") && !diff.contains("notes.md"),
        "{diff}"
    );
}

#[test]
fn the_base_follows_the_first_parent_line_and_not_the_dates_of_a_side_branch() {
    // main: a (72 ч) — e (20 ч) — merge (10 ч); side: s (40 ч) от a. Без --first-parent база —
    // s, и дифф не нёс бы файл s.
    let case = case_with_history("diff-first-parent", &[(72, "a.rs")]);
    run_git(&case, &["checkout", "-q", "-b", "side"], 40);
    commit_file(&case, 40, "s.rs");
    run_git(&case, &["checkout", "-q", "main"], 20);
    commit_file(&case, 20, "e.rs");
    run_git(
        &case,
        &["merge", "-q", "--no-ff", "-m", "merge", "side"],
        10,
    );
    let (code, stdout) = diff_run(&case, "10", "3");
    assert_eq!(code, 0, "{stdout}");
    let diff = fs::read_to_string(case.dir.join(DIFF_FILE)).expect("дифф дня");
    assert!(diff.contains("b/s.rs") && diff.contains("b/e.rs"), "{diff}");
    let base = run_git(&case, &["rev-parse", "HEAD~2"], 0);
    assert!(stdout.contains(&format!("from {base}:")), "{stdout}");
}

#[test]
fn a_young_history_has_the_empty_tree_as_the_base() {
    let case = case_with_history("diff-young", &[(5, "a.rs"), (1, "b.rs")]);
    let (code, stdout) = diff_run(&case, "10", "3");
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("the base is the empty tree"), "{stdout}");
    let diff = fs::read_to_string(case.dir.join(DIFF_FILE)).expect("дифф дня");
    assert!(diff.contains("b/a.rs") && diff.contains("b/b.rs"), "{diff}");
}

#[test]
fn an_empty_diff_is_exit_0_and_cargo_does_not_run() {
    // Новее базы изменён только не-Rust файл.
    let case = case_with_history("diff-empty", &[(72, "a.rs"), (1, "notes.md")]);
    let (code, stdout) = diff_run(&case, "10", "7");
    assert_eq!(code, 0, "{stdout}");
    assert_eq!(last_line(&stdout), "mutants: diff of the day is empty");
    assert!(case.argv("mutants-list").is_none(), "cargo --list вызван");
    assert!(case.argv("mutants").is_none(), "cargo mutants вызван");
}

#[test]
fn a_diff_without_mutants_is_exit_0_and_the_run_does_not_start() {
    let case = case_with_history("diff-no-mutants", &FOUR_DAYS);
    let last_result = leave_last_night_result(&case);
    let (code, stdout) = diff_run(&case, "10", "0");
    assert_eq!(code, 0, "{stdout}");
    assert_eq!(
        last_line(&stdout),
        "mutants: diff of the day has no mutants"
    );
    assert!(case.argv("mutants-list").is_some());
    assert!(case.argv("mutants").is_none(), "прогон без мутантов");
    assert!(!last_result.exists(), "результат прошлой ночи остался");
}

/// Аргументы прогона (не `--list`): без `--shard`, если выборки нет.
fn run_argv(case: &Case) -> Vec<String> {
    let argv = case.argv("mutants").expect("cargo mutants не вызван");
    assert_in_diff(case, &argv);
    argv
}

#[test]
fn a_diff_not_above_max_runs_whole_without_a_shard() {
    for (list, max) in [("5", "10"), ("10", "10"), ("1", "1")] {
        let case = case_with_history(&format!("diff-whole-{list}-{max}"), &FOUR_DAYS);
        let (code, stdout) = diff_run(&case, max, list);
        assert_eq!(code, 0, "{stdout}");
        let argv = run_argv(&case);
        assert!(
            !argv.iter().any(|a| a == "--shard"),
            "выборка при {list}/{max}: {argv:?}"
        );
        assert!(!argv.iter().any(|a| a == "--sharding"), "{argv:?}");
        for word in ["--workspace", "--test-tool", "nextest", "--in-diff"] {
            assert!(argv.iter().any(|a| a == word), "нет {word} в {argv:?}");
        }
        let tail = argv.len() - 3;
        assert_eq!(&argv[tail..], ["--", "--profile", "mutants"], "{argv:?}");
        assert_eq!(
            last_line(&stdout),
            format!(
                "mutants: diff of the day, {list} mutants, {list} taken: caught 0, missed 0, timeout 0, unviable 0 (cargo-mutants exit 0)"
            )
        );
    }
}

#[test]
fn a_diff_above_max_is_sampled_by_round_robin_shard_zero() {
    // (мутантов, max, шардов, взято): шард 0 из s берёт ceil(мутантов / s), не больше max.
    for (list, max, shards, taken) in [
        ("11", "5", 3, 4),
        ("6", "5", 2, 3),
        ("10", "5", 2, 5),
        ("2", "1", 2, 1),
    ] {
        let case = case_with_history(&format!("diff-sample-{list}-{max}"), &FOUR_DAYS);
        let (code, stdout) = diff_run(&case, max, list);
        assert_eq!(code, 0, "{stdout}");
        let argv = run_argv(&case);
        let shard = argv.iter().position(|a| a == "--shard").expect("--shard") + 1;
        assert_eq!(argv[shard], format!("0/{shards}"), "{list}/{max}: {argv:?}");
        let sharding = argv
            .iter()
            .position(|a| a == "--sharding")
            .expect("--sharding")
            + 1;
        assert_eq!(argv[sharding], "round-robin", "{argv:?}");
        assert!(argv.iter().any(|a| a == "--in-diff"), "{argv:?}");
        assert!(
            last_line(&stdout).starts_with(&format!(
                "mutants: diff of the day, {list} mutants, {taken} taken: caught"
            )),
            "{stdout}"
        );
    }
}

#[test]
fn bad_max_is_refused_with_usage_before_git_and_cargo_run() {
    for (name, args) in [
        ("none", &["diff"][..]),
        ("zero", &["diff", "0"][..]),
        ("zeros", &["diff", "00"][..]),
        ("leading-zero", &["diff", "010"][..]),
        ("word", &["diff", "many"][..]),
        ("negative", &["diff", "-3"][..]),
        ("empty", &["diff", ""][..]),
        ("extra", &["diff", "10", "3"][..]),
    ] {
        let case = case_with_history(&format!("diff-bad-{name}"), &FOUR_DAYS);
        let (code, _, stderr) = run_diff(&case, args, &[]);
        assert_eq!(code, 64, "{name}: {stderr}");
        assert!(
            stderr.contains("usage:"),
            "{name}: нет строки usage: {stderr}"
        );
        assert!(case.argv("mutants").is_none(), "{name}: cargo вызван");
        assert!(
            case.argv("mutants-list").is_none(),
            "{name}: cargo --list вызван"
        );
        assert!(
            !case.dir.join("out").exists(),
            "{name}: каталог результата создан"
        );
    }
}

#[test]
fn a_diff_run_with_code_0_2_3_is_a_measurement_with_the_numbers_on_the_last_line() {
    for code in ["0", "2", "3"] {
        let case = case_with_history(&format!("diff-code-{code}"), &FOUR_DAYS);
        let env = [
            ("FAKE_LIST", "20"),
            ("FAKE_CODE", code),
            ("FAKE_CAUGHT", "6"),
            ("FAKE_MISSED", "2"),
            ("FAKE_TIMEOUT", "1"),
            ("FAKE_UNVIABLE", "3"),
        ];
        let (exit, stdout, _) = run_diff(&case, &["diff", "12"], &env);
        assert_eq!(exit, 0, "код {code} должен быть замером: {stdout}");
        assert_eq!(
            last_line(&stdout),
            format!(
                "mutants: diff of the day, 20 mutants, 10 taken: caught 6, missed 2, timeout 1, unviable 3 (cargo-mutants exit {code})"
            )
        );
    }
}

#[test]
fn a_failed_diff_run_fails_the_step_with_the_code_of_cargo_mutants() {
    for code in [1, 4, 5, 70] {
        let case = case_with_history(&format!("diff-fail-{code}"), &FOUR_DAYS);
        let env = [("FAKE_LIST", "3"), ("FAKE_CODE", &code.to_string())];
        let (exit, stdout, _) = run_diff(&case, &["diff", "9"], &env);
        assert_eq!(exit, code, "{stdout}");
        let line = last_line(&stdout);
        assert!(
            line.contains("FAILED") && line.contains(&format!("exit {code}")),
            "{line}"
        );
        assert!(!line.contains("caught"), "провал назвал числа: {line}");
    }
}

#[test]
fn a_failed_list_fails_the_step_with_its_code_and_the_run_does_not_start() {
    let case = case_with_history("diff-list-fails", &FOUR_DAYS);
    let env = [("FAKE_LIST", "3"), ("FAKE_LIST_CODE", "7")];
    let (exit, stdout, _) = run_diff(&case, &["diff", "9"], &env);
    assert_eq!(exit, 7, "{stdout}");
    let line = last_line(&stdout);
    assert!(
        line.contains("FAILED") && line.contains("--list exit 7"),
        "{line}"
    );
    assert!(case.argv("mutants").is_none(), "прогон после отказа списка");
}

#[test]
fn the_environment_is_the_one_of_the_shard() {
    let case = case_with_history("diff-env", &FOUR_DAYS);
    let env = [
        ("FAKE_LIST", "3"),
        ("RUSTC_WORKSPACE_WRAPPER", "clippy-driver"),
    ];
    let (exit, stdout, _) = run_diff(&case, &["diff", "9"], &env);
    assert_eq!(exit, 0, "{stdout}");
    assert_eq!(
        case.target(),
        "unset",
        "CARGO_TARGET_DIR дошёл до cargo mutants"
    );
    assert_eq!(case.wrapper(), "", "обёртка дошла до cargo mutants");
    let argv = run_argv(&case);
    let out = argv.iter().position(|a| a == "--output").expect("--output") + 1;
    assert_eq!(argv[out], case.dir.join(DIFF_DIR).display().to_string());
    assert!(case.dir.join(DIFF_DIR).join("mutants.out").is_dir());
    assert!(
        !case.dir.join("out/mutants.out").exists(),
        "результат дифа лёг на место результата шарда"
    );
}
