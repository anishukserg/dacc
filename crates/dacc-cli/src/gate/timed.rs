//! Запуск процесса с тайм-аутом и убийством его группы (ADR-2026-082, работа
//! w-gate-extra-steps). Процесс идёт в своей группе процессов
//! (`process_group(0)`): дети и внуки шага — `cargo mutants`, `cargo llvm-cov` —
//! остаются в ней, и по истечении срока сигнал получает вся группа, а не только
//! ведущий процесс. Зависимостей нет: ожидание — `try_wait`, сигнал — программа
//! `kill`, как у замка (`lock`).
//!
//! Своя группа выводит шаг из-под Ctrl-C и сигналов, которые получает калитка:
//! убитая калитка оставила бы шаг сиротой. Поэтому в группе шага работает
//! сторож — короткий `sh`-цикл: раз в секунду он проверяет `kill -0` калитки и,
//! когда калитки нет, шлёт группе `TERM`, а по выходу ведущего процесса или по
//! истечении отсрочки — `KILL`. Нормальный конец шага калитка сторожу
//! объявляет сама: убивает его. Тайм-аут и сторож достают только группу шага:
//! процесс, ушедший из неё (`setsid`, свои группы у `nextest` после `KILL`),
//! остаётся.

use super::{start_fail, Fail};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// Шаг опроса `try_wait`.
const POLL: Duration = Duration::from_millis(20);

/// Сколько ведущий процесс получает на выход после `TERM`, прежде чем группу
/// добьёт `KILL`. `cargo nextest` по `TERM` снимает свои тесты — каждый в своей
/// группе процессов — и ему нужно время; двух секунд на это не хватало, и
/// `KILL` оставлял тесты сиротами.
const GRACE: Duration = Duration::from_secs(15);

/// Сторож группы шага: `$1` — процесс калитки, `$2` — группа шага (она же
/// ведущий процесс), `$3` — отсрочка в секундах. Сам сторож в этой группе и
/// `TERM` игнорирует, чтобы дожить до `KILL`, который уберёт и его.
const WATCHER: &str = "trap '' TERM
while kill -0 \"$1\" 2>/dev/null; do sleep 1; done
kill -TERM -- \"-$2\" 2>/dev/null
n=0
while kill -0 \"$2\" 2>/dev/null && [ \"$n\" -lt \"$3\" ]; do sleep 1; n=$((n+1)); done
kill -KILL -- \"-$2\" 2>/dev/null";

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
    let out = create(log)?;
    let err = out.try_clone().map_err(|error| not_opened(log, &error))?;
    run_to(command, out, err, timeout)
}

/// То же, но stdout уходит в `stdout_log`, а в `log` — только stderr: шаг, чей stdout
/// разбирается построчно, не смешивает его с сообщениями об ошибках. Stdout возвращается
/// прочитанным из собственного дескриптора калитки: шаг, удаливший или подменивший файл
/// `stdout_log`, вывода не прячет, а непрочитанный вывод — отказ, не пустая строка.
pub(super) fn run_timed_split(
    command: &mut Command,
    log: &Path,
    stdout_log: &Path,
    timeout: Option<u64>,
) -> Result<(Ended, String), Fail> {
    let mut ours = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(stdout_log)
        .map_err(|error| not_opened(stdout_log, &error))?;
    let theirs = ours
        .try_clone()
        .map_err(|error| not_opened(stdout_log, &error))?;
    let ended = run_to(command, theirs, create(log)?, timeout)?;
    let mut bytes = Vec::new();
    ours.seek(SeekFrom::Start(0))
        .and_then(|_| ours.read_to_end(&mut bytes))
        .map_err(|error| start_fail(format!("log {} not read: {error}", stdout_log.display())))?;
    Ok((ended, String::from_utf8_lossy(&bytes).into_owned()))
}

fn create(log: &Path) -> Result<File, Fail> {
    File::create(log).map_err(|error| not_opened(log, &error))
}

fn not_opened(log: &Path, error: &std::io::Error) -> Fail {
    start_fail(format!("log {} not opened: {error}", log.display()))
}

fn run_to(
    command: &mut Command,
    out: File,
    err: File,
    timeout: Option<u64>,
) -> Result<Ended, Fail> {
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
    let _watcher = Watcher::start(&child);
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

/// Сторож группы шага; уходит вместе с запуском.
struct Watcher(Option<Child>);

impl Watcher {
    /// Запускает сторожа в группе `child`. Не запустился — шаг идёт без сторожа,
    /// остаётся тайм-аут.
    fn start(child: &Child) -> Watcher {
        let pid = std::process::id().to_string();
        let group = child.id().to_string();
        let watcher = Command::new("sh")
            .args(["-c", WATCHER, "sh", &pid, &group])
            .arg(GRACE.as_secs().to_string())
            .process_group(i32::try_from(child.id()).unwrap_or(0))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .ok();
        Watcher(watcher)
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        if let Some(watcher) = &mut self.0 {
            let _ = watcher.kill();
            let _ = watcher.wait();
        }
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
