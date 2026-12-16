//! Первый круг ревью w-gate-extra-steps (ADR-2026-082): версия сверяется до
//! границы слова, шаг идёт с окружением сборки калитки, а калитку, убитую
//! сигналом, не переживает ни шаг, ни его внук.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 4 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 4 места на 2026-12-15"
)]
#![expect(
    clippy::missing_assert_message,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::similar_names, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 4 места на 2026-12-15")]

mod common;

use common::extra_steps::{alive, gate, project, script, step};
use common::tools;
use std::fs;
use std::path::Path;
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

/// Шаг печатает окружение сборки: каталог дерева калитки и запрет загрузки
/// тулчейна, хотя шаг — не cargo, а скрипт.
#[test]
fn a_step_runs_with_the_build_environment_of_the_gate() {
    let repo = project("extra-env", "");
    let env = script(
        &repo,
        "env.sh",
        "echo \"target=$CARGO_TARGET_DIR\"\necho \"auto=$RUSTUP_AUTO_INSTALL\"",
    );
    repo.write(
        "dacc.toml",
        &format!(
            "doctest_floor = \"0\"\nextra_steps = \"env\"\n{}",
            step("env", &format!("sh {env}"), "commit", "")
        ),
    );
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    let tree = fs::canonicalize(repo.path("target/gate-tree")).expect("каталог сборки дерева");
    assert!(
        run.stdout
            .lines()
            .any(|line| line == format!("target={}", tree.display())),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("\nauto=0\n"), "{}", run.output());
}

/// Цвет вывода cargo в окружении пользователя не доходит до шагов: журналы
/// шагов читают разборы калитки (заголовок `Doc-tests` журнала атак), и
/// ANSI в них — отказ на неизменном дереве. Шаг видит `never` при `always`.
#[test]
fn a_step_does_not_inherit_the_color_of_the_user_environment() {
    let repo = project("extra-color", "");
    let color = script(&repo, "color.sh", "echo \"color=$CARGO_TERM_COLOR\"");
    repo.write(
        "dacc.toml",
        &format!(
            "doctest_floor = \"0\"\nextra_steps = \"color\"\n{}",
            step("color", &format!("sh {color}"), "commit", "")
        ),
    );
    let run = repo.tool_env(&["gate"], &[("CARGO_TERM_COLOR", "always")]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.lines().any(|line| line == "color=never"),
        "{}",
        run.output()
    );
}

/// Закреплённое `faketool 1.2` принимает `1.2.3` и не принимает `1.20`.
#[test]
fn a_version_pin_does_not_accept_a_longer_number() {
    let repo = project("extra-pin", "");
    let tool = script(
        &repo,
        "faketool",
        "if [ \"$1\" = --version ]; then cat \"$0.version\"; exit 0; fi\necho ran",
    );
    let toml = format!(
        "doctest_floor = \"0\"\nextra_steps = \"t\"\n{}",
        step("t", &tool, "commit", "step_t_version = \"faketool 1.2\"\n")
    );
    repo.write("dacc.toml", &toml);
    let said = |text: &str| fs::write(format!("{tool}.version"), text).expect("версия");
    said("faketool 1.20\n");
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict().contains("tool version is not the pinned one"),
        "{}",
        run.output()
    );
    said("faketool 1.2.3\n");
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Калитка убита `signal`; шаг и внук (игнорирующий TERM) в своей группе
/// исчезают за несколько секунд, а не остаются сиротами.
fn the_step_does_not_outlive_the_gate(name: &str, signal: &str) {
    let repo = project(name, "");
    let leader = repo.beside("leader.pid");
    let grandchild = repo.beside("grandchild.pid");
    let slow = script(
        &repo,
        "slow.sh",
        &format!(
            "echo $$ > {}\nsh -c 'trap \"\" TERM; echo $$ > {}; exec sleep 300' &\nsleep 300",
            leader.display(),
            grandchild.display()
        ),
    );
    repo.write(
        "dacc.toml",
        &format!(
            "doctest_floor = \"0\"\nextra_steps = \"slow\"\n{}",
            step("slow", &format!("sh {slow}"), "commit", "")
        ),
    );
    let mut gate = Reaper(
        common::clean(common::BIN)
            .env("PATH", repo.path_with_fake_tools())
            .current_dir(repo.path(""))
            .arg("gate")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("калитка запущена"),
        vec![leader.clone(), grandchild.clone()],
    );
    wait_for(
        || grandchild.is_file() && leader.is_file(),
        "шаг не запустился",
    );
    let pids: Vec<String> = [&leader, &grandchild]
        .iter()
        .map(|path| fs::read_to_string(path).expect("номер").trim().to_owned())
        .collect();
    assert!(
        pids.iter().all(|pid| alive(pid)),
        "шаг не работает: {pids:?}"
    );

    let status = std::process::Command::new("kill")
        .args([signal, &gate.0.id().to_string()])
        .status()
        .expect("kill");
    assert!(status.success());
    gate.0.wait().expect("калитка завершилась");
    wait_for(
        || pids.iter().all(|pid| !alive(pid)),
        "шаг или его внук пережили калитку",
    );
}

fn wait_for(done: impl Fn() -> bool, what: &str) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !done() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(done(), "{what}");
}

/// Убирает за тестом, даже упавшим: калитку и группы шага по записанным номерам.
struct Reaper(Child, Vec<std::path::PathBuf>);

impl Drop for Reaper {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
        for file in &self.1 {
            if let Some(pid) = read_pid(file) {
                let _ = std::process::Command::new("kill")
                    .args(["-KILL", "--", &format!("-{pid}")])
                    .stderr(Stdio::null())
                    .status();
                let _ = std::process::Command::new("kill")
                    .args(["-KILL", &pid])
                    .stderr(Stdio::null())
                    .status();
            }
        }
    }
}

fn read_pid(file: &Path) -> Option<String> {
    fs::read_to_string(file)
        .ok()
        .map(|text| text.trim().to_owned())
        .filter(|pid| !pid.is_empty())
}

#[test]
fn a_step_does_not_outlive_a_gate_killed_by_sigkill() {
    tools::require_tool("cargo-nextest");
    the_step_does_not_outlive_the_gate("extra-orphan-kill", "-KILL");
}

#[test]
fn a_step_does_not_outlive_a_gate_stopped_by_sigint() {
    tools::require_tool("cargo-nextest");
    the_step_does_not_outlive_the_gate("extra-orphan-int", "-INT");
}
