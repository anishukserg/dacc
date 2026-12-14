//! Запуск процесса с тайм-аутом и убийством его группы (ADR-2026-082, работа
//! w-gate-extra-steps). Процесс идёт в своей группе процессов
//! (`process_group(0)`): дети и внуки шага — `cargo mutants`, `cargo llvm-cov` —
//! остаются в ней, и по истечении срока сигнал получает вся группа, а не только
//! ведущий процесс. Зависимостей нет: ожидание — `try_wait`, сигнал — программа
//! `kill`, как у замка (`lock`).

use super::{start_fail, Fail};
use std::fs::File;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// Шаг опроса `try_wait`.
const POLL: Duration = Duration::from_millis(20);

/// Сколько ведущий процесс получает на выход после `TERM`, прежде чем группу
/// добьёт `KILL`.
const GRACE: Duration = Duration::from_secs(2);

/// Чем кончился запуск.
pub(super) enum Ended {
    /// Процесс вышел сам.
    Exited(ExitStatus),
    /// Срок истёк, группа убита.
    TimedOut,
}

/// Запускает `command` с выводом в `log`; `timeout` — предел в секундах, `None` —
/// без предела.
pub(super) fn run_timed(
    command: &mut Command,
    log: &Path,
    timeout: Option<u64>,
) -> Result<Ended, Fail> {
    let not_opened =
        |error: std::io::Error| start_fail(format!("log {} not opened: {error}", log.display()));
    let out = File::create(log).map_err(not_opened)?;
    let err = out.try_clone().map_err(not_opened)?;
    let mut child = command
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err)
        .process_group(0)
        .spawn()
        .map_err(|error| {
            start_fail(format!(
                "{} did not start: {error}",
                command.get_program().to_string_lossy()
            ))
        })?;
    let started = Instant::now();
    let limit = timeout.map(Duration::from_secs);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(Ended::Exited(status)),
            Ok(None) => {}
            Err(error) => {
                signal(&child, "-KILL");
                return Err(start_fail(format!("process wait failed: {error}")));
            }
        }
        if limit.is_some_and(|limit| started.elapsed() >= limit) {
            terminate(&mut child);
            return Ok(Ended::TimedOut);
        }
        sleep(POLL);
    }
}

/// `TERM` группе, короткая отсрочка ведущему, затем `KILL` всей группе: внук,
/// игнорирующий `TERM`, и внук, пережившего ведущего, не остаются.
fn terminate(child: &mut Child) {
    signal(child, "-TERM");
    let waited = Instant::now();
    while waited.elapsed() < GRACE && matches!(child.try_wait(), Ok(None)) {
        sleep(POLL);
    }
    signal(child, "-KILL");
    let _ = child.wait();
}

/// Сигнал всей группе процесса: группа названа его идентификатором.
fn signal(child: &Child, signal: &str) {
    let _ = Command::new("kill")
        .args([signal, "--", &format!("-{}", child.id())])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
