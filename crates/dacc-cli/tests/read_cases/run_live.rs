//! Путь журнала известен до конца прогона (решение 73, работа w-dacc-run,
//! ревью, находка 1): долгий прогон, убитый таймаутом клиента или ушедший в
//! фон, не оставляет агента без имени журнала. Строка `log: <путь>` печатается
//! со сбросом буфера до запуска cargo — в тексте на stdout, при `--format json`
//! на stderr, чтобы последней строкой stdout остался исход.
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 3 места на 2026-12-15")]

use crate::common;

use common::fake_cargo::{kill_group, FakeCargo};
use common::TempRepo;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

/// Первая строка потока, пока процесс ещё работает; не дождались — провал.
fn first_line(stream: impl Read + Send + 'static) -> Option<String> {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let _ = BufReader::new(stream).read_line(&mut line);
        let _ = send.send(line);
    });
    receive.recv_timeout(Duration::from_secs(10)).ok()
}

#[test]
fn the_text_run_names_its_log_on_stdout_before_cargo_ends() {
    let repo = TempRepo::new("run-live-text");
    let fake = FakeCargo::new(&repo);
    let mut child = fake.spawn(&repo.root, &["run", "test"], "hang");
    let stdout = child.stdout.take().expect("stdout");
    let line = first_line(stdout);
    let still_running = child.try_wait().expect("состояние").is_none();
    kill_group(&mut child);
    let line = line.expect("строка log: не появилась, пока cargo работает");
    assert!(still_running, "процесс уже кончился: строка не была ранней");
    let path = PathBuf::from(line.trim_end().strip_prefix("log: ").expect(&line));
    // Журнал уже есть, и он тот самый, что окажется в каталоге сборки.
    assert!(path.is_file(), "{}", path.display());
    assert_eq!(fake.logs(), [path]);
}

#[test]
fn the_json_run_names_its_log_on_stderr_and_keeps_stdout_for_the_outcome() {
    let repo = TempRepo::new("run-live-json");
    let fake = FakeCargo::new(&repo);
    let mut child = fake.spawn(&repo.root, &["run", "test", "--format", "json"], "hang");
    let stderr = child.stderr.take().expect("stderr");
    let line = first_line(stderr);
    let mut stdout = child.stdout.take().expect("stdout");
    kill_group(&mut child);
    let line = line.expect("строка log: не появилась, пока cargo работает");
    let path = PathBuf::from(line.trim_end().strip_prefix("log: ").expect(&line));
    assert!(path.is_file(), "{}", path.display());
    // Убитый до конца прогон ничего не напечатал на stdout: исход — только в конце.
    let mut rest = String::new();
    let _ = stdout.read_to_string(&mut rest);
    assert_eq!(rest, "");
}

#[test]
fn a_finished_run_names_the_same_log_first_and_last() {
    let repo = TempRepo::new("run-live-finished");
    let fake = FakeCargo::new(&repo);
    let run = fake.tool(&repo.root, &["run", "check"], "ok", &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    let log = fake.logs().pop().expect("журнал");
    let first = run.stdout.lines().next().unwrap_or_default();
    assert_eq!(first, format!("log: {}", log.display()), "{}", run.output());
    assert!(
        run.stdout.contains(&format!("source: {}", log.display())),
        "{}",
        run.output()
    );
    // В машинной форме stdout не несёт строки log:, а stderr несёт.
    let json = fake.tool(&repo.root, &["run", "check", "--format", "json"], "ok", &[]);
    assert_eq!(json.code, 0, "{}", json.output());
    assert!(!json.stdout.contains("log: "), "{}", json.output());
    assert!(json.stderr.starts_with("log: "), "{}", json.stderr);
}
