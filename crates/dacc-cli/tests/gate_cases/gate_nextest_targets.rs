//! Цели `harness = false` под `cargo nextest run` (решение 74, работа
//! w-gate-nextest): nextest опрашивает бинарь через `--list --format terse`
//! прежде, чем что-то запустит, и то, что цель ответила, решает исход. Простой
//! `main`, печатающий строку, и `main`, выходящий с кодом, отказывают громко, а
//! digest называет цель; `main`, молча отвечающий на `--list`, не запускается
//! вовсе (запись l-nextest-harness-silent).

use crate::common;

use common::gate_probe::{probe_real, refused_at_the_test_step};
use std::fs;

/// Цели `harness = false`: nextest опрашивает бинарь через `--list`. Простой
/// `main`, печатающий строку, и `main`, выходящий с кодом, отказывают громко на
/// шаге тестов, и digest называет бинарь.
const HARNESS_FREE: &str = "\n[[test]]\nname = \"plain\"\nharness = false\n";

#[test]
fn a_plain_main_that_prints_refuses_loudly_and_the_digest_names_the_target() {
    let repo = probe_real(
        "gate-nextest-harness-print",
        HARNESS_FREE,
        &[(
            "tests/plain.rs",
            "fn main() {\n    println!(\"plain ran\");\n}\n",
        )],
        "",
    );
    let run = repo.tool(&["gate"]);
    refused_at_the_test_step(&run);
    assert!(
        run.stdout
            .contains("creating test list failed: for `probe::plain`"),
        "{}",
        run.output()
    );
}

#[test]
fn a_plain_main_that_exits_with_a_code_refuses_loudly_with_the_code() {
    let repo = probe_real(
        "gate-nextest-harness-exit",
        HARNESS_FREE,
        &[(
            "tests/plain.rs",
            "fn main() {\n    eprintln!(\"plain broke\");\n    std::process::exit(3);\n}\n",
        )],
        "",
    );
    let run = repo.tool(&["gate"]);
    refused_at_the_test_step(&run);
    assert!(
        run.stdout
            .contains("exited with exit code 3 (stderr: plain broke)"),
        "{}",
        run.output()
    );
}

/// Известное ограничение (запись l-nextest-harness-silent): цель с собственным
/// `main`, которая на `--list` молча возвращается, nextest не запускает вовсе, и
/// калитка зелёная, хотя цель упала бы как тест. Тест фиксирует границу, чтобы
/// её не забыли: исчезнет ограничение — тест покраснеет и потребует пересмотра.
#[test]
fn a_main_that_answers_list_silently_is_not_run_known_limitation() {
    let repo = probe_real(
        "gate-nextest-harness-silent",
        HARNESS_FREE,
        &[(
            "tests/plain.rs",
            "fn main() {\n    if std::env::args().any(|arg| arg == \"--list\") {\n        return;\n    }\n    std::process::exit(3);\n}\n",
        )],
        "",
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let log = fs::read_to_string(repo.path("target/gate-tree/test.log")).expect("журнал шага");
    assert!(log.contains("0 tests run"), "{log}");
}
