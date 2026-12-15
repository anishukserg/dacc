//! Шаг тестов на назначенной машине (решение 85, работа w-remote-tests).
//!
//! Клон назначает машину локальной настройкой git (`dacc.testHost`, `dacc.testDir`, `dacc.testEnv`),
//! а не ключом `dacc.toml`: адрес — свойство рабочего места. Настройка читается в корне клона, где
//! идёт калитка, и переменной окружения у неё нет: вложенная калитка в тесте, в том числе на самой
//! машине, не должна пойти по ssh. Без настройки шаг идёт, как в 1.1.
//!
//! Порядок: проба (ssh доступен, нужные программы на месте, каталоги созданы) → `rsync` проверяемого
//! дерева → одна ssh-сессия: замок каталога машины, версии `rustc`, `cargo` и `cargo-nextest`, перечень
//! дерева, `cargo nextest run` с теми же словами и флагами, что у локального прогона (`remote_script`).
//! Недоступная машина, сбой `rsync`, потерянная связь, занятый замок — строка и локальный прогон: шаг
//! не пропускается молча и не слабее. Расхождение версий и дерево на машине, не равное проверяемому —
//! отказ, а не локальный прогон: машина отвечает, и ответ — «не то дерево» или «не тот инструмент».
//! Удалённо идут только калитки с хешем содержимого — выгрузки (коммит, посадка): рабочее дерево с
//! `target` и мусором на машину не переносится.
//!
//! Имя и каталог машины остаются в настройке клона: в выводе калитки, журнале и вердикте их нет.
//! Каталог сборки на машине постоянный, `<testDir>/gate/<имя>/target` (прогрев), дерево — рядом,
//! `<testDir>/gate/<имя>/tree`, вне любого репозитория; `<имя>` — имя локального каталога сборки.

use super::cargo_steps::{nextest_args, Scope};
use super::remote_script as script;
use super::runner::{build_env, read_lossy, tree_command, without_nextest_env};
use super::timed::{run_timed, Ended};
use super::{fail, start_fail, Fail, Gate};
use crate::git;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Ключ настройки git: адресат ssh, можно псевдоним из `~/.ssh/config`.
const HOST_KEY: &str = "dacc.testHost";
/// Ключ настройки git: абсолютный каталог на машине.
const DIR_KEY: &str = "dacc.testDir";
/// Ключ настройки git: необязательный файл окружения, который на машине подключается через `.`.
const ENV_KEY: &str = "dacc.testEnv";

/// Срок пробы, секунды.
const PROBE_TIMEOUT: u64 = 60;
/// Срок локального перечня дерева и версий, секунды.
const LOCAL_TIMEOUT: u64 = 300;
/// Срок копирования дерева, секунды: дольше — машина считается недоступной.
const RSYNC_TIMEOUT: u64 = 1800;

/// Опции ssh: только неинтерактивный, обрыв связи замечается за минуту.
const SSH_OPTIONS: [&str; 8] = [
    "-o",
    "BatchMode=yes",
    "-o",
    "ConnectTimeout=10",
    "-o",
    "ServerAliveInterval=15",
    "-o",
    "ServerAliveCountMax=4",
];

/// Назначенная машина.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Machine {
    host: String,
    dir: String,
    env: Option<String>,
}

/// Пути на машине для одного каталога сборки.
struct Paths {
    tree: String,
    target: String,
    lock: String,
}

/// Результат подготовки: что сверять и где лежит дерево.
struct Prepared {
    paths: Paths,
    manifest: PathBuf,
    list: String,
    versions: String,
}

/// Допустимый символ пути на машине: путь попадает в команды оболочки и `rsync` без экранирования
/// `rsync`-стороны, поэтому берётся узкий набор.
fn path_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "/._-+@%=,:".contains(c)
}

/// Абсолютный путь из допустимых символов, иначе — отказ с именем ключа.
fn absolute(key: &str, value: &str) -> Result<(), String> {
    if value.starts_with('/') && value.chars().all(path_char) {
        Ok(())
    } else {
        Err(format!(
            "{key} must be an absolute path of letters, digits and / . _ - + @ % = , :"
        ))
    }
}

impl Machine {
    /// Настройка клона из значений ключей; пустое — не задано. Адрес без каталога — отказ с именем
    /// недостающего ключа; каталог или файл окружения без адреса настройкой не считаются.
    fn from_values(
        host: Option<String>,
        dir: Option<String>,
        env: Option<String>,
    ) -> Result<Option<Machine>, String> {
        let Some(host) = host else {
            return Ok(None);
        };
        if host.starts_with('-') || host.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(format!(
                "{HOST_KEY} must be an ssh destination: no spaces, no leading dash"
            ));
        }
        let Some(dir) = dir else {
            return Err(format!(
                "{HOST_KEY} is set but {DIR_KEY} is not — git config --local {DIR_KEY} <absolute directory on the test machine>"
            ));
        };
        absolute(DIR_KEY, &dir)?;
        if let Some(env) = &env {
            absolute(ENV_KEY, env)?;
        }
        Ok(Some(Machine {
            host,
            dir: dir.trim_end_matches('/').to_owned(),
            env,
        }))
    }

    /// Настройка клона `root`; нет адреса — `None`, шаг идёт, как в 1.1.
    pub(super) fn read(root: &Path) -> Result<Option<Machine>, Fail> {
        let value = |key: &str| {
            git::read(root, &["config", "--get", key])
                .map(|text| text.trim().to_owned())
                .filter(|text| !text.is_empty())
        };
        Machine::from_values(value(HOST_KEY), value(DIR_KEY), value(ENV_KEY)).map_err(start_fail)
    }

    /// ssh к машине без команды.
    fn ssh(&self) -> Command {
        let mut ssh = Command::new("ssh");
        ssh.args(SSH_OPTIONS).arg(&self.host);
        ssh
    }

    /// Пути каталога сборки `name` на машине.
    fn paths(&self, name: &str) -> Paths {
        let base = format!("{}/gate", self.dir);
        Paths {
            tree: format!("{base}/{name}/tree"),
            target: format!("{base}/{name}/target"),
            lock: format!("{base}/{name}.lock"),
        }
    }
}

/// Строка о том, что шаг идёт здесь; без имени машины.
fn here<T>(reason: &str) -> Result<Option<T>, Fail> {
    println!("test machine: {reason} — tests run here");
    Ok(None)
}

/// Вывод в одну строку для отказа.
fn flat(text: &str) -> String {
    text.lines().collect::<Vec<_>>().join("; ")
}

impl Gate {
    /// Только проверка настройки: отказ раньше долгих шагов, а не на шаге тестов.
    pub(super) fn remote_settings(&self) -> Result<(), Fail> {
        Machine::read(&self.root).map(|_| ())
    }

    /// Шаг тестов на назначенной машине. `None` — машины нет или она не годится, шаг идёт здесь;
    /// `Some` — путь журнала прогона на машине, который прошёл.
    pub(super) fn remote_tests(
        &mut self,
        manifest: &Path,
        scope: &Scope<'_>,
        label: &str,
    ) -> Result<Option<PathBuf>, Fail> {
        let Some(machine) = Machine::read(&self.root)? else {
            return Ok(None);
        };
        if self.content_hash.is_none() {
            return here("the working tree is not an export");
        }
        let Some(prepared) = self.remote_prepare(&machine, manifest)? else {
            return Ok(None);
        };
        self.remote_run(&machine, &prepared, scope, label)
    }

    /// Проба, локальные сведения для сверки и копирование дерева.
    fn remote_prepare(&self, machine: &Machine, manifest: &Path) -> Result<Option<Prepared>, Fail> {
        let Ok(relative) = manifest.strip_prefix(&self.tree) else {
            return here("the manifest is outside the tree");
        };
        let name = self
            .target
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| name.chars().all(path_char));
        let Some(name) = name else {
            return here("the build directory has no portable name");
        };
        let paths = machine.paths(&name);
        let mut ssh = machine.ssh();
        ssh.arg(script::probe(&[&paths.tree, &paths.target]));
        match run_timed(
            &mut ssh,
            &self.target.join("remote-probe.log"),
            Some(PROBE_TIMEOUT),
        ) {
            Ok(Ended::Exited(status)) if status.success() => {}
            Ok(Ended::Exited(status)) if status.code() == Some(script::MISSING) => {
                let log = read_lossy(&self.target.join("remote-probe.log"));
                return here(&format!("{} on the test machine", script::first_line(&log)));
            }
            Ok(Ended::Exited(status)) if status.code().is_some_and(|code| code != 255) => {
                return here("the test machine cannot be prepared");
            }
            _ => return here("the test machine is unreachable"),
        }
        let list = self.local_listing()?;
        let versions = self.local_versions()?;
        if !self.remote_copy(machine, &paths) {
            return here("the tree was not copied");
        }
        Ok(Some(Prepared {
            manifest: PathBuf::from(&paths.tree).join(relative),
            paths,
            list,
            versions,
        }))
    }

    /// Хеш перечня проверяемого дерева той же командой, что на машине.
    fn local_listing(&self) -> Result<String, Fail> {
        let mut sh = tree_command("sh", &self.tree);
        sh.args(["-c", script::LISTING]);
        let log = self.target.join("remote-listing.log");
        run_timed(&mut sh, &log, Some(LOCAL_TIMEOUT))?;
        let digest = read_lossy(&log).trim().to_owned();
        if digest.len() == 64 && digest.chars().all(|c| c.is_ascii_hexdigit()) {
            Ok(digest)
        } else {
            Err(start_fail(
                "cannot list the checked tree for the test machine — sha256sum, find, sort and xargs are needed",
            ))
        }
    }

    /// Версии инструментов в дереве той же командой, что на машине.
    fn local_versions(&self) -> Result<String, Fail> {
        let mut sh = tree_command("sh", &self.tree);
        build_env(&mut sh, &self.target);
        without_nextest_env(&mut sh).args(["-c", script::VERSIONS]);
        let log = self.target.join("remote-versions.log");
        run_timed(&mut sh, &log, Some(LOCAL_TIMEOUT))?;
        Ok(read_lossy(&log).trim_end_matches('\n').to_owned())
    }

    /// Копия дерева на машину: `rsync -rlt --delete` поверх того же ssh. Времена файлов сохраняются —
    /// от них зависит инкрементальная сборка; бит исполнения (`-E`) тоже. Лишнее на машине удаляется.
    fn remote_copy(&self, machine: &Machine, paths: &Paths) -> bool {
        let mut shell = String::from("ssh");
        for option in SSH_OPTIONS {
            shell.push(' ');
            shell.push_str(option);
        }
        let mut rsync = Command::new("rsync");
        rsync
            .args(["-rlt", "-E", "--delete", "-e", &shell])
            .arg(format!("{}/", self.tree.display()))
            .arg(format!("{}:{}/", machine.host, paths.tree));
        let log = self.target.join("remote-rsync.log");
        matches!(
            run_timed(&mut rsync, &log, Some(RSYNC_TIMEOUT)),
            Ok(Ended::Exited(status)) if status.success()
        )
    }

    /// Сессия на машине: прогон держит открытой трубу стандартного ввода ssh, пока идёт, — её конец
    /// убивает прогон на машине (`remote_script::WRAPPER`).
    fn remote_run(
        &mut self,
        machine: &Machine,
        prepared: &Prepared,
        scope: &Scope<'_>,
        label: &str,
    ) -> Result<Option<PathBuf>, Fail> {
        let paths = &prepared.paths;
        let cargo: Vec<String> = nextest_args(prepared.manifest.as_os_str(), scope)
            .iter()
            .map(|word| word.to_string_lossy().into_owned())
            .collect();
        let wait = crate::lock::Lock::wait_from_env(
            super::build_lock::WAIT_VAR,
            crate::commit::DEFAULT_TIMEOUT,
        )
        .as_secs()
        .to_string();
        let words = [
            machine.env.as_deref().unwrap_or(""),
            &paths.tree,
            &paths.target,
            &prepared.list,
            &prepared.versions,
            &paths.lock,
            &wait,
        ];
        let log = self.target.join("test.log");
        let not_opened = |error: std::io::Error| {
            start_fail(format!("log {} not opened: {error}", log.display()))
        };
        let out = File::create(&log).map_err(not_opened)?;
        let err = out.try_clone().map_err(not_opened)?;
        let mut ssh = machine.ssh();
        ssh.arg(script::session(&words, &cargo))
            .stdin(Stdio::piped())
            .stdout(out)
            .stderr(err);
        println!("test machine: the tests run on the test machine");
        let Ok(mut child) = ssh.spawn() else {
            return here("ssh did not start");
        };
        let held = child.stdin.take();
        let status = child.wait();
        drop(held);
        let code = status.ok().and_then(|status| status.code());
        let text = read_lossy(&log);
        let refusal = |kind: (&str, i32)| code == Some(kind.1) && script::marked(&text, kind.0);
        if refusal(script::TREE) {
            return Err(start_fail(
                "the tree on the test machine differs from the checked tree",
            ));
        }
        if refusal(script::VERSIONS_DIFFER) {
            let there = flat(
                text.lines()
                    .skip(1)
                    .collect::<Vec<_>>()
                    .join("\n")
                    .trim_end(),
            );
            return Err(start_fail(format!(
                "tool versions on the test machine differ from the local ones — here: {}; there: {there}",
                flat(&prepared.versions)
            )));
        }
        if refusal(script::ENV_FILE) {
            return Err(start_fail(format!(
                "{ENV_KEY} is not readable on the test machine"
            )));
        }
        if refusal(script::BUSY) {
            return here("the lock of the test machine directory is held by another run");
        }
        if code == Some(255) {
            return here("the connection to the test machine was lost");
        }
        if code == Some(0) {
            self.passed += 1;
            return Ok(Some(log));
        }
        super::runner::show_failure("test", &log);
        let shown = code.map_or_else(|| "signal".to_owned(), |code| code.to_string());
        Err(fail(format!("{label} (code {shown})")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some(text: &str) -> Option<String> {
        Some(text.to_owned())
    }

    #[test]
    fn no_host_means_no_machine_whatever_the_other_keys_say() {
        assert_eq!(Machine::from_values(None, some("/d"), some("/e")), Ok(None));
        assert_eq!(Machine::from_values(None, None, None), Ok(None));
    }

    #[test]
    fn a_host_without_a_directory_is_refused_naming_the_missing_key() {
        let problem = Machine::from_values(some("box"), None, None).expect_err("отказ");
        assert!(problem.contains(DIR_KEY), "{problem}");
    }

    #[test]
    fn a_host_and_a_directory_make_a_machine() {
        let machine = Machine::from_values(some("box"), some("/srv/dacc/"), some("/srv/env.sh"))
            .expect("настройка")
            .expect("машина");
        assert_eq!(machine.host, "box");
        assert_eq!(machine.dir, "/srv/dacc");
        assert_eq!(machine.env.as_deref(), Some("/srv/env.sh"));
        let paths = machine.paths("gate-land");
        assert_eq!(paths.tree, "/srv/dacc/gate/gate-land/tree");
        assert_eq!(paths.target, "/srv/dacc/gate/gate-land/target");
        assert_eq!(paths.lock, "/srv/dacc/gate/gate-land.lock");
    }

    #[test]
    fn a_dash_in_front_of_the_host_and_an_unsafe_path_are_refused_with_the_key() {
        let host =
            Machine::from_values(some("-oProxyCommand=x"), some("/d"), None).expect_err("отказ");
        assert!(host.contains(HOST_KEY), "{host}");
        for dir in ["relative/dir", "/with space", "/semi;colon", "/dollar$x"] {
            let problem = Machine::from_values(some("box"), some(dir), None).expect_err(dir);
            assert!(problem.contains(DIR_KEY), "{problem}");
        }
        let env = Machine::from_values(some("box"), some("/d"), some("env.sh")).expect_err("env");
        assert!(env.contains(ENV_KEY), "{env}");
    }
}
