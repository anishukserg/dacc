//! Шаг тестов калитки на назначенной машине (решение 85, работа w-remote-tests): подставной `ssh`
//! исполняет остаток слов локально, и «машина» — каталог рядом с репозиторием (`common::remote`).
//! Обёртка с концом ввода проверена модульным тестом `gate::remote_script`.

mod common;

use common::gate_probe::{refused_at_the_test_step, script};
use common::remote::{listing, words_after_the_manifest, Fixture, HOST};
use std::fs;
use std::process::Command;

/// Слова шага после пути манифеста, как их закрепило решение 74: охват и девять флагов.
const WORDS: [&str; 10] = [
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
];

/// Единственная строка запуска `cargo nextest run`, не считая версий.
fn nextest_run(fixture: &Fixture) -> String {
    let lines = fixture.lines("cargo ");
    assert_eq!(lines.len(), 1, "{lines:?}");
    lines.into_iter().next().unwrap_or_default()
}

#[test]
fn without_a_machine_the_step_is_the_old_one_and_ssh_is_not_called() {
    let fixture = Fixture::new("remote-none");
    let run = fixture.gate(&[]);
    refused_at_the_test_step(&run);
    assert!(fixture.lines("ssh ").is_empty(), "{}", fixture.calls());
    assert!(!run.output().contains("test machine"), "{}", run.output());
    assert_eq!(words_after_the_manifest(&nextest_run(&fixture)), WORDS);
}

#[test]
fn with_a_machine_the_run_goes_through_ssh_with_the_same_words_and_the_same_tree() {
    let fixture = Fixture::new("remote-run");
    fixture.assign();
    let run = fixture.gate(&[]);
    refused_at_the_test_step(&run);
    assert!(
        run.stdout.contains("the tests run on the test machine"),
        "{}",
        run.output()
    );

    // Слова те же, что у прогона без машины; путь манифеста и каталог сборки — на машине.
    let line = nextest_run(&fixture);
    assert_eq!(words_after_the_manifest(&line), WORDS, "{line}");
    let tree = fixture.machine.join("gate/gate/tree");
    let target = fixture.machine.join("gate/gate/target");
    let parts: Vec<&str> = line.trim_start_matches("cargo ").splitn(3, '|').collect();
    assert_eq!(parts[0], target.to_str().expect("путь"), "{line}");
    assert!(parts[1].ends_with("gate/gate/tree"), "{line}");
    assert!(
        parts[2].contains(&format!("--manifest-path {}/Cargo.toml", tree.display())),
        "{line}"
    );
    // Окружение чистое: профиль nextest из окружения до машины не дошёл.
    assert_eq!(fixture.nextest_env(), "");

    // Опции ssh — как в решении: без вопросов, с таймаутами; и проба, rsync, сессия — по ssh.
    let ssh = fixture.lines("ssh ");
    assert!(ssh.len() >= 3, "{ssh:?}");
    for call in &ssh {
        assert!(
            call.starts_with("ssh -o BatchMode=yes -o ConnectTimeout=10 -o ServerAliveInterval=15 -o ServerAliveCountMax=4 "),
            "{line}"
        );
    }
    assert!(
        ssh.iter().any(|call| call.contains("rsync --server")),
        "{ssh:?}"
    );

    // Перечень дерева на «машине» равен выгрузке: содержимое, ссылки, времена, бит исполнения.
    let diff = Command::new("diff")
        .arg("-r")
        .arg(&fixture.export)
        .arg(&tree)
        .output()
        .expect("diff");
    assert!(
        diff.status.success(),
        "{}",
        String::from_utf8_lossy(&diff.stdout)
    );
    assert_eq!(listing(&tree), listing(&fixture.export));
    assert!(listing(&tree).contains("./tool.sh"), "{}", listing(&tree));
}

#[test]
fn different_tool_versions_on_the_machine_are_a_refusal_naming_both() {
    let fixture = Fixture::new("remote-versions");
    fixture.assign();
    let other = fixture.repo.beside("other-bin");
    fs::create_dir_all(&other).expect("каталог");
    script(&other.join("rustc"), "#!/bin/sh\necho 'rustc 9.9.9-fake'\n");
    let env_file = fixture.repo.outside(
        "machine-env.sh",
        &format!("PATH={}:$PATH\nexport PATH\n", other.display()),
    );
    fixture
        .repo
        .git(&["config", "dacc.testEnv", env_file.to_str().expect("путь")]);
    fixture.assign();

    let run = fixture.gate(&[]);
    assert_eq!(run.code, 2, "{}", run.output());
    let verdict = run.verdict();
    assert!(
        verdict.starts_with("GATE FAIL: tool versions on the test machine differ"),
        "{verdict}"
    );
    assert!(verdict.contains("here: rustc 1.0.0-fake;"), "{verdict}");
    assert!(verdict.contains("there: rustc 9.9.9-fake;"), "{verdict}");
    assert!(verdict.ends_with("[start-error]"), "{verdict}");
    // До тестов дело не дошло: ни на машине, ни здесь.
    assert!(fixture.lines("cargo ").is_empty(), "{}", fixture.calls());
}

#[test]
fn an_unreachable_machine_runs_the_tests_here_with_a_line() {
    let fixture = Fixture::new("remote-down");
    fixture.assign();
    let run = fixture.gate(&[("FAKE_SSH_DOWN", "1")]);
    refused_at_the_test_step(&run);
    assert!(
        run.stdout
            .contains("test machine: the test machine is unreachable — tests run here"),
        "{}",
        run.output()
    );
    // Локальный прогон: каталог сборки — клона, а не машины.
    let line = nextest_run(&fixture);
    let local = fixture.repo.root.join("target/gate");
    assert!(
        line.starts_with(&format!("cargo {}|", local.display())),
        "{line}"
    );
    assert_eq!(words_after_the_manifest(&line), WORDS);
    assert!(!fixture.machine.join("gate").exists());
}

#[test]
fn a_tree_changed_on_the_machine_after_the_copy_is_a_refusal_and_no_tests_run() {
    let fixture = Fixture::new("remote-tamper");
    fixture.assign();
    fixture.tampering_rsync();
    let run = fixture.gate(&[("TAMPER", "1")]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "GATE FAIL: the tree on the test machine differs from the checked tree [start-error]",
        "{}",
        run.output()
    );
    assert!(fixture.lines("cargo ").is_empty(), "{}", fixture.calls());

    // Тот же rsync без порчи — тесты идут.
    let again = fixture.gate(&[]);
    refused_at_the_test_step(&again);
    assert_eq!(fixture.lines("cargo ").len(), 1, "{}", fixture.calls());
}

#[test]
fn a_host_without_a_directory_is_refused_naming_the_key_before_any_step() {
    let fixture = Fixture::new("remote-no-dir");
    fixture.repo.git(&["config", "dacc.testHost", HOST]);
    let run = fixture.gate(&[]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(run.verdict().contains("dacc.testDir"), "{}", run.output());
    assert!(run.verdict().ends_with("[start-error]"), "{}", run.output());
    assert_eq!(fixture.calls(), "", "до первого шага cargo не дошло");
}

#[test]
fn the_working_tree_gate_without_a_content_hash_runs_the_tests_here_with_a_line() {
    let fixture = Fixture::new("remote-working-tree");
    fixture.assign();
    let run = fixture.gate_working_tree(&[]);
    refused_at_the_test_step(&run);
    assert!(
        run.stdout
            .contains("test machine: the working tree is not an export — tests run here"),
        "{}",
        run.output()
    );
    assert!(fixture.lines("ssh ").is_empty(), "{}", fixture.calls());
    assert_eq!(fixture.lines("cargo ").len(), 1, "{}", fixture.calls());
}

#[test]
fn the_machine_name_and_directory_are_nowhere_in_the_records_or_the_output() {
    let fixture = Fixture::new("remote-secret");
    fixture.assign();
    let runs = [fixture.gate(&[]), fixture.gate(&[("FAKE_SSH_DOWN", "1")])];
    let dir = fixture.machine.to_str().expect("путь").to_owned();
    for run in &runs {
        for secret in [HOST, dir.as_str()] {
            assert!(!run.output().contains(secret), "{}", run.output());
        }
    }
    // Ни в одном файле клона, кроме его настройки: отслеживаемые файлы, журнал и всё прочее.
    for secret in [HOST, dir.as_str()] {
        let found = Command::new("grep")
            .args(["-rIl", "--exclude-dir=target", "--exclude=config", secret])
            .arg(&fixture.repo.root)
            .output()
            .expect("grep");
        assert_eq!(
            String::from_utf8_lossy(&found.stdout),
            "",
            "{secret} найден в записях клона"
        );
    }
}
