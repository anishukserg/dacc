//! Шаг тестов калитки на назначенной машине (решение 85, работа w-remote-tests): подставной `ssh`
//! исполняет остаток слов локально, и «машина» — каталог рядом с репозиторием (`common::remote`).
//! Обёртка с концом ввода проверена модульным тестом `gate::remote_script`.

use crate::common;

use common::gate_probe::{refused_at_the_test_step, script};
use common::remote::{listing, words_after_the_manifest, Fixture, HOST};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

/// Слова шага после пути манифеста, как их закрепило решение 74: охват и десять флагов.
const WORDS: [&str; 11] = [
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
    "--success-output=never",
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
fn with_the_profile_key_the_machine_gets_the_profile_and_not_the_filter_override() {
    // Ярус тестов коммита (ADR-2026-084): слова собирает одна функция, и на машину уходит то же,
    // что идёт локально: `--profile fast` вместо `--ignore-default-filter`.
    let fixture = Fixture::new("remote-profile");
    fixture.write_export("dacc.toml", "commit_test_profile = \"fast\"\n");
    fixture.assign();
    let run = fixture.gate(&[]);
    refused_at_the_test_step(&run);
    assert!(
        run.stdout.contains("the tests run on the test machine"),
        "{}",
        run.output()
    );
    let line = nextest_run(&fixture);
    let kept = WORDS
        .into_iter()
        .filter(|w| *w != "--ignore-default-filter");
    let expected: Vec<String> = kept
        .chain(["--profile", "fast"])
        .map(str::to_owned)
        .collect();
    assert_eq!(words_after_the_manifest(&line), expected, "{line}");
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
    let trees = fixture.machine_trees();
    assert_eq!(trees.len(), 1, "{trees:?}");
    let tree = trees[0].clone();
    let target = tree.with_file_name("target");
    let parts: Vec<&str> = line.trim_start_matches("cargo ").splitn(3, '|').collect();
    assert_eq!(parts[0], target.to_str().expect("путь"), "{line}");
    assert_eq!(parts[1], tree.to_str().expect("путь"), "{line}");
    let name = tree.parent().and_then(|dir| dir.file_name()).expect("имя");
    let name = name.to_string_lossy();
    let hash = name.strip_prefix("gate-").expect("gate-<хеш>");
    assert!(
        hash.len() == 12 && hash.chars().all(|c| c.is_ascii_hexdigit()),
        "{name}"
    );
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

/// Порча дерева на машине после копии, каждая — свой вид сверки: содержимое, бит исполнения, цель
/// ссылки, тот же размер и время. Каждая — отказ без запуска тестов; следующая калитка перекопирует
/// дерево (`-c`, `-E`) и проходит до шага тестов.
#[test]
fn every_kind_of_change_on_the_machine_after_the_copy_is_a_refusal_and_the_next_gate_recopies() {
    let fixture = Fixture::new("remote-tamper");
    fixture.assign();
    fixture.tampering_rsync();
    let mut passes = 0;
    for kind in ["content", "exec", "link", "same"] {
        let run = fixture.gate(&[("TAMPER", kind)]);
        assert_eq!(run.code, 2, "{kind}: {}", run.output());
        assert_eq!(
            run.verdict(),
            "GATE FAIL: the tree on the test machine differs from the checked tree [start-error]",
            "{kind}: {}",
            run.output()
        );
        assert_eq!(fixture.lines("cargo ").len(), passes, "{kind}");

        // Тот же rsync без порчи — дерево перекопировано, тесты идут.
        let again = fixture.gate(&[]);
        refused_at_the_test_step(&again);
        passes += 1;
        assert_eq!(fixture.lines("cargo ").len(), passes, "{kind}");
    }
}

/// Бит исполнения у неизменного файла между двумя калитками подряд переносится (`rsync -E`).
#[test]
fn a_changed_executable_bit_is_carried_to_the_machine_by_the_next_gate() {
    let fixture = Fixture::new("remote-exec-bit");
    fixture.assign();
    refused_at_the_test_step(&fixture.gate(&[]));
    let tool = fixture.export.join("tool.sh");
    let mut mode = fs::metadata(&tool).expect("права").permissions();
    mode.set_mode(0o644);
    fs::set_permissions(&tool, mode).expect("права сняты");
    refused_at_the_test_step(&fixture.gate(&[]));
    assert_eq!(fixture.lines("cargo ").len(), 2, "{}", fixture.calls());
    let trees = fixture.machine_trees();
    assert_eq!(listing(&trees[0]), listing(&fixture.export));
}

/// Сбой до `cargo` на машине — отметка `setup` и понятный отказ, а не провал nextest с кодом 1.
#[test]
fn a_failure_before_cargo_on_the_machine_is_a_setup_refusal() {
    let fixture = Fixture::new("remote-setup");
    fixture.assign();
    fixture.tampering_rsync();
    let run = fixture.gate(&[("TAMPER", "nocd")]);
    for tree in fixture.machine_trees() {
        fs::set_permissions(&tree, fs::Permissions::from_mode(0o755)).expect("права");
    }
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: the test machine could not start the run"),
        "{}",
        run.output()
    );
    assert!(fixture.lines("cargo ").is_empty(), "{}", fixture.calls());
}

/// Строка вывода тестов, похожая на отметку, но без метки этого прогона, отказом сверки не считается.
#[test]
fn a_mark_without_the_token_of_the_run_in_the_test_output_is_only_a_failed_test() {
    let fixture = Fixture::new("remote-forged");
    fixture.assign();
    let run = fixture.gate(&[("FORGE", "1")]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: cargo nextest run --all-targets (code 97)"),
        "{}",
        run.output()
    );
}

/// Два рабочих дерева клона с одной настройкой получают разные каталоги на машине.
#[test]
fn two_worktrees_with_one_setting_get_different_directories_on_the_machine() {
    let fixture = Fixture::new("remote-worktrees");
    fixture.assign();
    fixture.repo.git(&["add", "-A"]);
    fixture.repo.git(&["commit", "-q", "-m", "tree"]);
    let linked = fixture.repo.beside("linked");
    fixture.repo.git(&[
        "worktree",
        "add",
        "-q",
        linked.to_str().expect("путь"),
        "-b",
        "linked",
    ]);
    refused_at_the_test_step(&fixture.gate(&[]));
    let run = fixture.gate_in(&linked, &[]);
    refused_at_the_test_step(&run);
    assert_eq!(
        fixture.machine_trees().len(),
        2,
        "{:?}",
        fixture.machine_trees()
    );
    let targets: Vec<String> = fixture
        .lines("cargo ")
        .iter()
        .map(|line| line.split('|').next().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(targets.len(), 2, "{targets:?}");
    assert_ne!(targets[0], targets[1], "{targets:?}");
}

/// Глобальная настройка git машину не назначает: ключи — настройка клона.
#[test]
fn a_global_git_setting_does_not_assign_a_machine() {
    let fixture = Fixture::new("remote-global");
    let global = fixture.repo.outside(
        "global.gitconfig",
        &format!(
            "[dacc]\n\ttestHost = {HOST}\n\ttestDir = {}\n",
            fixture.machine.display()
        ),
    );
    let run = fixture.gate(&[("GIT_CONFIG_GLOBAL", global.to_str().expect("путь"))]);
    refused_at_the_test_step(&run);
    assert!(fixture.lines("ssh ").is_empty(), "{}", fixture.calls());
    assert!(!run.output().contains("test machine"), "{}", run.output());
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

/// Пол числа тестов (работа w-gate-tests-floor) сверяется и у удалённого прогона: журнал один, и
/// число идёт из того же итога nextest, что пришёл с машины.
#[test]
fn the_floor_is_checked_on_the_log_that_came_from_the_machine() {
    let fixture = Fixture::new("remote-floor");
    fixture.write_export("dacc.toml", "tests_floor = \"5\"\n");
    fixture.assign();
    let summary = |passed: u32| {
        format!(
            "    Starting {passed} tests across 1 binary\n     Summary [   0.1s] {passed} tests run: {passed} passed, 0 skipped"
        )
    };
    let below = fixture.gate(&[("SUMMARY", &summary(3))]);
    refused_at_the_test_step(&below);
    assert!(
        below.verdict().contains("tests passed 3 at floor 5"),
        "{}",
        below.output()
    );
    assert!(!fixture.lines("ssh ").is_empty(), "{}", fixture.calls());
    // Пол выполнен: отказ, если он есть, приходит не от шага тестов, а там, где вывод доходит до
    // вердикта, в нём названо число.
    let met = fixture.gate(&[("SUMMARY", &summary(5))]);
    assert!(
        !met.verdict()
            .starts_with("GATE FAIL: cargo nextest run --all-targets"),
        "{}",
        met.output()
    );
    assert!(!met.output().contains("at floor"), "{}", met.output());
    assert!(
        met.output().contains("tests passed 5") || !met.verdict().starts_with("GATE OK"),
        "{}",
        met.output()
    );
}

/// Посадка с профилем коммита в настройке: на машине идут все тесты, и пол сверяется.
#[test]
fn the_full_gate_on_the_machine_checks_the_floor_despite_the_commit_profile() {
    let fixture = Fixture::new("remote-floor-full");
    fixture.write_export(
        "dacc.toml",
        "tests_floor = \"5\"\ncommit_test_profile = \"fast\"\n",
    );
    fixture.assign();
    let summary = "    Starting 3 tests across 1 binary\n     Summary [   0.1s] 3 tests run: 3 passed, 0 skipped";
    let run = fixture.gate_full(&[("SUMMARY", summary)]);
    refused_at_the_test_step(&run);
    assert!(
        run.verdict().contains("tests passed 3 at floor 5"),
        "{}",
        run.output()
    );
    assert!(!fixture.lines("ssh ").is_empty(), "{}", fixture.calls());
}
