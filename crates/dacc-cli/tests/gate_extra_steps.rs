//! Добавочные шаги калитки (ADR-2026-082, работа w-gate-extra-steps): команды
//! проекта из `dacc.toml` идут по ярусам commit, land и nightly. Шаги —
//! подставные скрипты в каталоге сценария; крейт — минимальный, на котором
//! калитка проходит.

mod common;

use common::{tools, Run, TempRepo};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::Instant;

/// Минимальный крейт, где калитка проходит; `toml` — остаток `dacc.toml`.
fn project(name: &str, toml: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write("dacc.toml", &format!("doctest_floor = \"0\"\n{toml}"));
    tools::require_tool("cargo-nextest");
    repo
}

/// Исполняемый скрипт в каталоге сценария; возвращает его путь для `dacc.toml`.
fn script(repo: &TempRepo, name: &str, body: &str) -> String {
    let path = repo.outside(name, &format!("#!/bin/sh\n{body}\n"));
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("права скрипта");
    path.to_str().expect("путь в UTF-8").to_owned()
}

/// Шаг `name` с командой `command` и ярусом `tier` и, если нужно, остатком ключей.
fn step(name: &str, command: &str, tier: &str, rest: &str) -> String {
    format!("step_{name}_command = \"{command}\"\nstep_{name}_tier = \"{tier}\"\n{rest}")
}

fn log(repo: &TempRepo, name: &str) -> std::path::PathBuf {
    repo.path(&format!("target/gate-tree/extra-{name}.log"))
}

fn gate(repo: &TempRepo, args: &[&str]) -> Run {
    let mut all = vec!["gate"];
    all.extend_from_slice(args);
    repo.tool(&all)
}

/// Процесс жив: есть в /proc и не зомби.
fn alive(pid: &str) -> bool {
    fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|stat| {
        stat.rsplit_once(')')
            .is_some_and(|(_, rest)| !rest.trim_start().starts_with('Z'))
    })
}

/// Без добавочных шагов строка вердикта прежняя, байт в байт; с шагом — та же
/// строка плюс `extra 1 of 1`, а встроенный счёт не меняется.
#[test]
fn a_passing_step_is_named_in_the_verdict_and_the_old_line_is_unchanged() {
    let repo = project("extra-pass", "");
    let plain = gate(&repo, &[]);
    assert_eq!(plain.code, 0, "{}", plain.output());
    // Дерево сценария — не проект DACC: часть шагов не выполняется, и счёт это
    // называет; без шагов проекта строка — прежняя.
    let old = plain.verdict().to_owned();
    assert!(
        old.starts_with("GATE OK (6 of 16, 10 not run; attacks 0; not run: "),
        "{old}"
    );

    let ok = script(&repo, "ok.sh", "echo extra-step-says-hello");
    repo.write(
        "dacc.toml",
        &format!(
            "doctest_floor = \"0\"\nextra_steps = \"ok\"\n{}",
            step(
                "ok",
                &format!("sh {ok}"),
                "commit",
                "step_ok_timeout = \"60\"\n"
            )
        ),
    );
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    // Встроенный счёт тот же (`of 16`), добавочные названы отдельно.
    assert!(run.verdict().contains(" of 16"), "{}", run.output());
    assert!(
        run.verdict().contains("; extra 1 of 1; attacks 0"),
        "{}",
        run.output()
    );
    assert!(!old.contains("extra"), "{old}");
    // Первая строка шага — его вердикт; вывод и путь журнала названы.
    let first = run
        .stdout
        .lines()
        .find(|line| line.starts_with("extra step"))
        .expect("строка шага");
    assert!(
        first.starts_with("extra step ok: ok in "),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("extra-step-says-hello"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("full output: "), "{}", run.output());
    assert!(fs::read_to_string(log(&repo, "ok"))
        .expect("журнал шага")
        .contains("extra-step-says-hello"));
}

#[test]
fn a_failing_step_fails_the_gate_with_its_name() {
    let repo = project("extra-fail", "");
    let bad = script(&repo, "bad.sh", "echo about-to-fail >&2\nexit 3");
    repo.write(
        "dacc.toml",
        &format!(
            "doctest_floor = \"0\"\nextra_steps = \"bad\"\n{}",
            step("bad", &format!("sh {bad}"), "commit", "")
        ),
    );
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "GATE FAIL: extra step bad: failed (code 3) [step-failed]",
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("about-to-fail"), "{}", run.output());
}

/// Тайм-аут: вердикт «timed out», и убиты не только ведущий процесс, но и внук,
/// игнорирующий TERM.
#[test]
fn a_timed_out_step_fails_and_its_grandchildren_are_killed() {
    let repo = project("extra-timeout", "");
    let pid = repo.beside("grandchild.pid");
    let slow = script(
        &repo,
        "slow.sh",
        &format!(
            "sh -c 'trap \"\" TERM; echo $$ > {}; exec sleep 300' &\nsleep 300",
            pid.display()
        ),
    );
    repo.write(
        "dacc.toml",
        &format!(
            "doctest_floor = \"0\"\nextra_steps = \"slow\"\n{}",
            step(
                "slow",
                &format!("sh {slow}"),
                "commit",
                "step_slow_timeout = \"1\"\n"
            )
        ),
    );
    let started = Instant::now();
    let run = gate(&repo, &[]);
    assert!(started.elapsed().as_secs() < 120, "калитка ждала шаг");
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "GATE FAIL: extra step slow: timed out after 1 s [step-failed]",
        "{}",
        run.output()
    );
    let grandchild = fs::read_to_string(&pid).expect("внук записал свой номер");
    // Сигнал доставлен до выхода калитки; ядру нужно мгновение, чтобы убрать
    // процесс, и нагруженная машина его растягивает.
    let deadline = Instant::now() + std::time::Duration::from_secs(10);
    while alive(grandchild.trim()) && Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(
        !alive(grandchild.trim()),
        "внук шага пережил тайм-аут: {}",
        grandchild.trim()
    );
}

/// Шаг чужого яруса не запускается: land — только с `--full`, nightly — только с
/// `--nightly`; commit идёт и в ярусе land.
#[test]
fn a_step_of_another_tier_does_not_run() {
    let repo = project("extra-tiers", "");
    let mark = |name: &str| script(&repo, &format!("{name}.sh"), &format!("echo {name}"));
    let (commit, land, night) = (mark("c"), mark("l"), mark("n"));
    repo.write(
        "dacc.toml",
        &format!(
            "doctest_floor = \"0\"\nextra_steps = \"c l n\"\n{}{}{}",
            step("c", &format!("sh {commit}"), "commit", ""),
            step("l", &format!("sh {land}"), "land", ""),
            step("n", &format!("sh {night}"), "nightly", ""),
        ),
    );
    // Обычный прогон: только commit.
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict()
            .contains("10 not run; extra 1 of 1; attacks 0"),
        "{}",
        run.output()
    );
    assert!(log(&repo, "c").is_file());
    assert!(!log(&repo, "l").exists(), "land-шаг без --full");
    assert!(!log(&repo, "n").exists(), "nightly-шаг без --nightly");
    fs::remove_file(log(&repo, "c")).expect("журнал убран");

    // Ярус land: commit и land, но не nightly.
    let run = gate(&repo, &["--full"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().contains("; extra 2 of 2;"),
        "{}",
        run.output()
    );
    assert!(log(&repo, "c").is_file() && log(&repo, "l").is_file());
    assert!(!log(&repo, "n").exists(), "nightly-шаг в ярусе land");
}

/// `--nightly` запускает только ночные шаги: ни встроенных, ни шагов других
/// ярусов; без ночных шагов и с флагом другого яруса — отказ запуска.
#[test]
fn nightly_runs_only_the_nightly_steps() {
    let repo = project("extra-nightly", "");
    let mark = |name: &str| script(&repo, &format!("{name}.sh"), &format!("echo {name}-ran"));
    let (commit, night) = (mark("c"), mark("n"));
    repo.write(
        "dacc.toml",
        &format!(
            "doctest_floor = \"0\"\nextra_steps = \"c n\"\n{}{}",
            step("c", &format!("sh {commit}"), "commit", ""),
            step("n", &format!("sh {night}"), "nightly", ""),
        ),
    );
    let run = gate(&repo, &["--nightly"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run.verdict(), "GATE OK (nightly tier: 1 of 1; steps: n)");
    assert!(log(&repo, "n").is_file());
    assert!(!log(&repo, "c").exists(), "commit-шаг в ночном прогоне");
    for builtin in ["fmt", "clippy", "test", "attacks", "probe"] {
        assert!(
            !repo
                .path(&format!("target/gate-tree/{builtin}.log"))
                .exists(),
            "ночной прогон гонит встроенный шаг {builtin}"
        );
    }
    let json = gate(&repo, &["--nightly", "--format", "json"]);
    assert!(
        json.verdict().contains(
            "\"gate\":{\"ok\":true,\"passed\":1,\"total\":1,\"tier\":\"nightly\",\"steps\":[\"n\"]}"
        ),
        "{}",
        json.output()
    );

    let both = gate(&repo, &["--nightly", "--full"]);
    assert_eq!(both.code, 2, "{}", both.output());
    assert!(both.verdict().contains("--nightly"), "{}", both.output());

    repo.write(
        "dacc.toml",
        &format!(
            "doctest_floor = \"0\"\nextra_steps = \"c\"\n{}",
            step("c", &format!("sh {commit}"), "commit", "")
        ),
    );
    let none = gate(&repo, &["--nightly"]);
    assert_eq!(none.code, 2, "{}", none.output());
    assert!(
        none.verdict().contains("no nightly steps"),
        "{}",
        none.output()
    );
}

/// Закреплённая версия: вывод `--version` начинается с неё — шаг идёт; иначе
/// отказ до всех шагов, и шаг не запущен.
#[test]
fn a_wrong_tool_version_refuses_before_the_step_runs() {
    let repo = project("extra-version", "");
    let tool = script(
        &repo,
        "faketool",
        "if [ \"$1\" = --version ]; then echo 'faketool 1.2.3'; exit 0; fi\necho ran",
    );
    let toml = |pin: &str| {
        format!(
            "doctest_floor = \"0\"\nextra_steps = \"t\"\n{}",
            step(
                "t",
                &tool,
                "commit",
                &format!("step_t_version = \"{pin}\"\n")
            )
        )
    };
    repo.write("dacc.toml", &toml("faketool 2"));
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict()
            .contains("extra step t: tool version is not the pinned one")
            && run.verdict().contains("faketool 1.2.3")
            && run.verdict().contains("faketool 2"),
        "{}",
        run.output()
    );
    assert!(!log(&repo, "t").exists(), "шаг запущен при чужой версии");
    // Отказ раньше встроенных шагов: журнала clippy нет.
    assert!(
        !repo.path("target/gate-tree/clippy.log").exists(),
        "{}",
        run.output()
    );

    repo.write("dacc.toml", &toml("faketool 1.2"));
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().contains("; extra 1 of 1;"),
        "{}",
        run.output()
    );
}

/// Ответ по шагу — не больше 8 КБ, с пометкой `shown X of Y`; полный журнал цел.
#[test]
fn a_long_step_output_is_cut_to_eight_kilobytes() {
    let repo = project("extra-long", "");
    let noisy = script(
        &repo,
        "noisy.sh",
        "i=0\nwhile [ $i -lt 5000 ]; do echo \"noise line $i\"; i=$((i+1)); done\nexit 1",
    );
    repo.write(
        "dacc.toml",
        &format!(
            "doctest_floor = \"0\"\nextra_steps = \"noisy\"\n{}",
            step("noisy", &format!("sh {noisy}"), "commit", "")
        ),
    );
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    let from = run.stdout.find("extra step noisy").expect("ответ шага");
    let answer = &run.stdout[from..run.stdout.rfind("GATE FAIL").expect("вердикт")];
    assert!(answer.len() <= 8 * 1024, "{} байт", answer.len());
    assert!(
        answer
            .lines()
            .nth(1)
            .is_some_and(|line| line.starts_with("shown ") && line.contains(" of ")),
        "{answer}"
    );
    assert!(answer.contains("noise line 4999"), "хвост журнала остался");
    let full = fs::read_to_string(log(&repo, "noisy")).expect("журнал");
    assert!(full.contains("noise line 0\n"), "полный журнал цел");
}

/// Команда проекта (`gate_command`) шаги не заменяет: они идут после неё.
#[test]
fn extra_steps_run_after_a_delegated_gate_command() {
    let repo = project("extra-delegated", "");
    let ok = script(&repo, "ok.sh", "echo extra");
    repo.write(
        "dacc.toml",
        &format!(
            "doctest_floor = \"0\"\ngate_command = \"true\"\nextra_steps = \"ok\"\n{}",
            step("ok", &format!("sh {ok}"), "commit", "")
        ),
    );
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().contains("; extra 1 of 1;"),
        "{}",
        run.output()
    );
    assert!(Path::new(&repo.path("target/gate-tree/project.log")).is_file());
    assert!(log(&repo, "ok").is_file());
}

/// Согласованность ключей проверяет разбор настройки: отказ — ошибка запуска с
/// ясной строкой.
#[test]
fn an_inconsistent_step_family_refuses_the_gate_start() {
    let repo = project(
        "extra-config",
        "extra_steps = \"a\"\nstep_a_tier = \"commit\"\n",
    );
    let run = gate(&repo, &[]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict()
            .contains("step `a` has no key `step_a_command`"),
        "{}",
        run.output()
    );
}
