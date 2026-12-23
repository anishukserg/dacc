//! `cargo dacc run <test|clippy|check|build|doc|nextest> [аргументы cargo]
//! [--format json]` (решение 73, работа w-dacc-run, w-digest-nextest, RFC-0004):
//! запускает cargo одним вызовом — без оболочки, отдельными словами, с
//! `--message-format=json` сразу после глагола, — пишет полный вывод в журнал
//! каталога сборки и печатает digest тем же кодом, что и отказ шага калитки, и
//! путь к журналу. Глагол `nextest` — это `cargo nextest run
//! --cargo-message-format=json`, и только он: другие подкоманды nextest
//! раннер не запускает; без установленного `cargo-nextest` — отказ.
//!
//! Код выхода решает cargo, а не digest: успех cargo — 0, провал или смерть по
//! сигналу — 1, отказ запуска (глагол вне списка, `--config`, `-Z`, свой
//! `--message-format`, нет `cargo-nextest`, каталог сборки назвать нечем, журнал
//! не открыт) — 2.
//! Вердикт — последняя строка: `RUN OK <глагол>`, `RUN FAILED <глагол> (cargo
//! code N)` либо `(signal)`, `RUN REFUSED: …`. Каталог сборки называет `cargo
//! metadata --no-deps`: у проекта бывает `build.target-dir`, а CARGO_TARGET_DIR
//! окружения уважается и не переопределяется.
//!
//! Команда работает в любом cargo-дереве, без реестра и git, и не пишет ни в
//! реестр, ни в журнал работ: прогон не заменяет калитку и не доказывает
//! приземление. Границы названы: разрешение по префиксу `cargo dacc run` не
//! сильнее разрешения `cargo test` — прогон исполняет код дерева, который
//! агент может править; закрытый список глаголов этого не меняет.

use super::{run_args, run_log, run_report};
use crate::format::Format;
use crate::json_read::{self, Value};
use crate::work::{usage, Refusal};
use crate::{code, gate, sweep};
use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const FORM: &str = "run <test|clippy|check|build|doc|nextest> [cargo args] [--format json]";

/// Программа, без которой глагол `nextest` не запускается.
const NEXTEST_PROGRAM: &str = "cargo-nextest";

/// Сколько первых строк stderr `cargo metadata` попадает в причину отказа.
const METADATA_LINES: usize = 5;

#[dacc_derive::doc_anchor(id = "run-keeps-the-full-log")]
pub(super) fn run(args: &[OsString]) -> Result<u8, Refusal> {
    let plan = run_args::parse(args, FORM)?;
    // Отказ до `cargo metadata` и до журнала: без инструмента нечего запускать.
    if plan.verb == run_args::NEXTEST && !gate::installed(NEXTEST_PROGRAM) {
        return Err(usage(
            code::RUN_NEXTEST_MISSING,
            format!(
                "run: the nextest verb needs {NEXTEST_PROGRAM}, which does not answer --version"
            ),
        ));
    }
    let dir = std::env::current_dir().map_err(|error| {
        usage(
            code::RUN_NOT_STARTED,
            format!("run: the current directory is not readable: {error}"),
        )
    })?;
    let target = target_directory(&dir, plan.manifest.as_deref())?;
    let log = run_log::new_log(&target, plan.verb)?;
    announce(&log, plan.format == Format::Json);
    let mut command = cargo(&dir);
    command
        .args(run_args::leading(plan.verb))
        .args(&plan.cargo_args);
    // Общий замок каталога сборки — с запуска cargo до записи журнала использования (w-build-dir-sweep,
    // ADR-2026-086): чистка соседнего прогона не удалит то, что cargo собирает и запускает. Он отпущен
    // до чистки этого же прогона: один процесс не держит общий замок, беря исключительный.
    let building = sweep::hold_build(&target);
    let status = gate::run_logged(&mut command, &log)
        .map_err(|fail| usage(code::RUN_NOT_STARTED, format!("run: {}", fail.step)))?;
    // Журнал использования каталога сборки и чистка: сбой даёт строку на stderr, а код выхода
    // решает cargo, как и прежде.
    let tree = sweep::Tree::open(&dir);
    sweep::record_log(&target, &gate::read_lossy(&log), tree.keep_days);
    drop(building);
    sweep::finish(std::slice::from_ref(&target), &tree);
    Ok(run_report::report(
        plan.verb,
        status,
        &log,
        plan.format == Format::Json,
    ))
}

/// Строка `log: <путь>` до запуска cargo, со сбросом буфера: долгий прогон, убитый
/// таймаутом клиента или ушедший в фон, не оставляет агента без имени журнала. В
/// машинной форме она идёт на stderr — последней строкой stdout остаётся исход.
fn announce(log: &Path, json: bool) {
    if json {
        eprintln!("log: {}", log.display());
    } else {
        println!("log: {}", log.display());
        let _ = std::io::stdout().flush();
    }
}

/// cargo дерева в каталоге `dir`: гигиена окружения калитки (переменные GIT_*
/// хука и RUSTUP_TOOLCHAIN родителя сняты) и запрет загрузки тулчейна внутри
/// прогона. Каталог сборки не навязывается: CARGO_TARGET_DIR берётся из
/// окружения как есть.
fn cargo(dir: &Path) -> Command {
    let mut command = gate::tree_command("cargo", dir);
    command.env("RUSTUP_AUTO_INSTALL", "0");
    command
}

/// Каталог сборки дерева по `cargo metadata --no-deps`; манифест пользователя,
/// если он назван, идёт и сюда. Назвать каталог нечем — отказ: журнала некуда
/// положить.
pub(super) fn target_directory(dir: &Path, manifest: Option<&OsStr>) -> Result<PathBuf, Refusal> {
    let no_tree = |why: String| {
        usage(
            code::RUN_NO_CARGO_TREE,
            format!("run: cargo metadata names no target directory: {why}"),
        )
    };
    let mut command = cargo(dir);
    command.args(["metadata", "--no-deps", "--format-version", "1"]);
    if let Some(path) = manifest {
        command.arg("--manifest-path").arg(path);
    }
    let output = command
        .stdin(Stdio::null())
        .output()
        .map_err(|error| no_tree(format!("cargo did not start: {error}")))?;
    if !output.status.success() {
        return Err(no_tree(stderr_head(&String::from_utf8_lossy(
            &output.stderr,
        ))));
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|_| no_tree("cargo metadata printed non-UTF-8 text".to_owned()))?;
    let metadata = json_read::parse(&text).map_err(no_tree)?;
    metadata
        .get("target_directory")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .ok_or_else(|| no_tree("the answer has no `target_directory`".to_owned()))
}

/// Первые непустые строки stderr: причина cargo стоит в начале.
fn stderr_head(stderr: &str) -> String {
    let lines: Vec<&str> = stderr
        .lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .take(METADATA_LINES)
        .collect();
    if lines.is_empty() {
        "cargo metadata failed without a message".to_owned()
    } else {
        lines.join(" | ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Окружение ребёнка: что снято, что задано, что не навязано.
    #[test]
    fn the_child_environment_is_scrubbed_and_never_names_a_target_directory() {
        let command = cargo(Path::new("/some/tree"));
        let envs: Vec<(&OsStr, Option<&OsStr>)> = command.get_envs().collect();
        let value = |name: &str| envs.iter().find(|(key, _)| *key == OsStr::new(name));
        assert_eq!(
            value("RUSTUP_AUTO_INSTALL"),
            Some(&(OsStr::new("RUSTUP_AUTO_INSTALL"), Some(OsStr::new("0"))))
        );
        // Снято (None), а не задано: родительский тулчейн не перекрывает дерево.
        assert_eq!(
            value("RUSTUP_TOOLCHAIN"),
            Some(&(OsStr::new("RUSTUP_TOOLCHAIN"), None))
        );
        // CARGO_TARGET_DIR не упомянут вовсе: берётся из окружения как есть.
        assert!(value("CARGO_TARGET_DIR").is_none());
        assert_eq!(command.get_program(), OsStr::new("cargo"));
        assert_eq!(command.get_current_dir(), Some(Path::new("/some/tree")));
    }

    #[test]
    fn the_reason_of_a_failed_metadata_is_its_first_lines() {
        let stderr = "error: unclosed array\n\n --> Cargo.toml:1:12\nc\nd\ne\nf\n";
        // Пустые строки пропущены, берутся первые пять непустых.
        assert_eq!(
            stderr_head(stderr),
            "error: unclosed array |  --> Cargo.toml:1:12 | c | d | e"
        );
        assert_eq!(stderr_head(""), "cargo metadata failed without a message");
    }
}
