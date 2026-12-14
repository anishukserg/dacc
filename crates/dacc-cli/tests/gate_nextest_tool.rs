//! Шаг тестов калитки и инструмент (решение 74, работа w-gate-nextest): точный
//! argv и окружение, которые видит подставной `cargo`; отказ без cargo-nextest;
//! псевдоним `nextest` в настройке дерева; отказ старого nextest на флаге,
//! которого он не знает.

mod common;

use common::gate_probe::{
    probe, probe_real, refused_at_the_test_step, script, which, FAKE_NEXTEST, TWO,
};
use std::fs;
use std::os::unix::fs::symlink;

/// Подставной `cargo`: пишет аргументы каждого запуска в `CALL_LOG`, а для
/// `nextest` ещё окружение, и отказывает на нём, чтобы калитка остановилась
/// сразу за шагом тестов.
const FAKE_CARGO: &str = r#"#!/bin/sh
printf '%s\n' "$*" >> "$CALL_LOG"
if [ "$1" = nextest ]; then
    env | grep -E '^(__)?NEXTEST' | sort > "$ENV_LOG"
    printf 'KEEP=%s\n' "$KEEP_ME" >> "$ENV_LOG"
    exit 1
fi
exit 0
"#;

#[test]
fn the_step_gets_exactly_the_pinned_arguments_and_no_nextest_environment() {
    let repo = probe("gate-nextest-argv", "", &[], "");
    let bin = repo.beside("bin");
    fs::create_dir_all(&bin).expect("каталог подмены");
    script(&bin.join("cargo"), FAKE_CARGO);
    script(&bin.join("cargo-nextest"), FAKE_NEXTEST);
    let calls = repo.outside("calls.log", "");
    let env_log = repo.outside("env.log", "");
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let run = repo.tool_env(
        &["gate"],
        &[
            ("PATH", &path),
            ("CALL_LOG", calls.to_str().unwrap()),
            ("ENV_LOG", env_log.to_str().unwrap()),
            ("KEEP_ME", "kept"),
            // Профиль, повторы и уровни вывода из окружения, а также служебные
            // переменные самого nextest, которые тот выставляет процессам тестов.
            ("NEXTEST_PROFILE", "ci"),
            ("NEXTEST_RETRIES", "5"),
            ("NEXTEST_STATUS_LEVEL", "none"),
            ("NEXTEST_EXPERIMENTAL_X", "1"),
            ("NEXTEST", "1"),
            ("__NEXTEST_ORIG_Y", "1"),
        ],
    );
    refused_at_the_test_step(&run);
    let calls = fs::read_to_string(&calls).expect("журнал запусков");
    let line = calls
        .lines()
        .find(|line| line.starts_with("nextest "))
        .unwrap_or_else(|| panic!("nextest не запускался:\n{calls}"));
    let words: Vec<&str> = line.split_whitespace().collect();
    let manifest = words
        .iter()
        .position(|word| *word == "--manifest-path")
        .expect("манифест назван");
    assert_eq!(words[..manifest], ["nextest", "run"], "{line}");
    assert!(
        words[manifest + 1].ends_with("/Cargo.toml"),
        "{}",
        words[manifest + 1]
    );
    assert_eq!(
        words[manifest + 2..],
        [
            "--workspace",
            "--all-targets",
            "--no-fail-fast",
            "--locked",
            "--cargo-message-format=json",
            "--no-tests=pass",
            "--retries=0",
            "--ignore-default-filter",
            "--status-level=fail",
            "--failure-output=immediate",
        ],
        "{line}"
    );
    // Тесты — только через nextest: `cargo test` без `--doc` шаг не зовёт.
    assert!(
        !calls.lines().any(|line| line.starts_with("test ")),
        "{calls}"
    );
    let env = fs::read_to_string(&env_log).expect("окружение шага");
    assert_eq!(
        env, "KEEP=kept\n",
        "в окружении шага остались переменные nextest"
    );
}

#[test]
fn without_cargo_nextest_the_gate_refuses_before_any_long_step_and_does_not_fall_back() {
    let repo = probe("gate-nextest-missing", "", &[], "");
    let bin = repo.beside("bin");
    fs::create_dir_all(&bin).expect("каталог подмены");
    // PATH из одного каталога: git и подставной cargo, но не cargo-nextest.
    script(
        &bin.join("cargo"),
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$CALL_LOG\"\nexit 0\n",
    );
    symlink(which("git"), bin.join("git")).expect("git в каталоге подмены");
    let calls = repo.outside("calls.log", "");
    let only = bin.display().to_string();
    let env = [
        ("PATH", only.as_str()),
        ("CALL_LOG", calls.to_str().unwrap()),
    ];

    let run = repo.tool_env(&["gate"], &env);
    assert_eq!(run.code, 2, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "GATE FAIL: cargo-nextest is not installed — cargo install --locked cargo-nextest [start-error]",
        "{}",
        run.output()
    );
    // Отказ раньше fmt и clippy и без отката на cargo test: cargo не звали.
    assert_eq!(
        fs::read_to_string(&calls).expect("журнал"),
        "",
        "{}",
        run.output()
    );

    // Проект с командой калитки (gate_command) решение не касается.
    symlink(which("true"), bin.join("true")).expect("true в каталоге подмены");
    repo.write(
        "dacc.toml",
        "doctest_floor = \"0\"\ngate_command = \"true\"\n",
    );
    let delegated = repo.tool_env(&["gate"], &env);
    assert!(
        !delegated.output().contains("is not installed"),
        "{}",
        delegated.output()
    );
}

#[test]
fn an_alias_that_replaces_nextest_does_not_pass_the_step() {
    // Псевдоним `nextest` в `.cargo/config.toml` дерева заменяет внешнюю
    // подкоманду (встроенную `test` псевдоним не перекрывает): команда выходит с
    // нулём, не запустив тестов. Код выхода шага о прогоне ничего не говорит,
    // свидетельство — итог nextest в журнале; без него шаг отказывает.
    let alias = "[alias]\nnextest = [\"version\", \"--help\"]\n";
    for (name, files) in [
        ("failing", &[("tests/two.rs", TWO)][..]),
        ("empty", &[][..]),
    ] {
        let repo = probe_real(&format!("gate-nextest-alias-{name}"), "", files, "");
        repo.write(".cargo/config.toml", alias);
        let run = repo.tool(&["gate"]);
        refused_at_the_test_step(&run);
        assert!(
            run.verdict().contains("the log has no nextest summary"),
            "{name}\n{}",
            run.output()
        );
        assert!(run.verdict().ends_with("[step-failed]"), "{}", run.output());
    }
}

/// Настоящий ответ clap на незнакомый флаг (nextest 0.9.137, флаг выдуман):
/// так же откажет более старый nextest на флаге, которого он не знает.
const CLAP_TEXT: &str = "error: unexpected argument '--zzz-unknown' found\n\n  tip: to pass '--zzz-unknown' as a value, use '-- --zzz-unknown'\n\nUsage: cargo nextest run [OPTIONS] [FILTERS]... [-- <FILTERS_AND_ARGS>...]\n\nFor more information, try '--help'.\n";

#[test]
fn a_nextest_that_does_not_know_a_flag_refuses_loudly_and_the_digest_names_it() {
    let repo = probe("gate-nextest-old", "", &[], "");
    let bin = repo.beside("bin");
    fs::create_dir_all(&bin).expect("каталог подмены");
    script(
        &bin.join("cargo"),
        "#!/bin/sh\nif [ \"$1\" = nextest ]; then\n    cat \"$CLAP_TEXT\" >&2\n    exit 2\nfi\nexit 0\n",
    );
    script(&bin.join("cargo-nextest"), FAKE_NEXTEST);
    let text = repo.outside("clap.txt", CLAP_TEXT);
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let run = repo.tool_env(
        &["gate"],
        &[("PATH", &path), ("CLAP_TEXT", text.to_str().unwrap())],
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: cargo nextest run --all-targets (code 2)"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout
            .contains("unexpected argument '--zzz-unknown' found"),
        "{}",
        run.output()
    );
}
