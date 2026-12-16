//! Шаг тестов на назначенной машине (решение 85, работа w-remote-tests).
//!
//! Клон назначает машину локальной настройкой git (`dacc.testHost`, `dacc.testDir`, `dacc.testEnv`),
//! а не ключом `dacc.toml`: адрес — свойство рабочего места. Настройка читается в корне клона, где
//! идёт калитка, и переменной окружения у неё нет: вложенная калитка в тесте, в том числе на самой
//! машине, не должна пойти по ssh. Без настройки шаг идёт, как в 1.1.
//!
//! Порядок: проба (ssh доступен, нужные программы на месте, каталоги созданы) → `rsync` проверяемого
//! дерева под замком каталога машины → одна ssh-сессия под тем же замком: версии `rustc`, `cargo` и
//! `cargo-nextest`, перечень дерева, `cargo nextest run` с теми же словами и флагами, что у локального
//! прогона (`remote_script`).
//! Недоступная машина, сбой `rsync`, потерянная связь, занятый замок — строка и локальный прогон: шаг
//! не пропускается молча и не слабее. Расхождение версий и дерево на машине, не равное проверяемому —
//! отказ, а не локальный прогон: машина отвечает, и ответ — «не то дерево» или «не тот инструмент».
//! Удалённо идут только калитки с хешем содержимого — выгрузки (коммит, посадка): рабочее дерево с
//! `target` и мусором на машину не переносится.
//!
//! Имя и каталог машины остаются в настройке клона и не попадают в коммитимые файлы — журнал, вердикт,
//! записи; отказы и строки калитки их не называют. В выводе на терминал хвост журнала тестов может
//! содержать пути машины: это вывод самих тестов.
//!
//! Каталог на машине свой у каждого локального каталога сборки: `<testDir>/gate/<имя>-<h>/{tree,target}`
//! (постоянный, прогрев; вне любого репозитория), где `<имя>` — имя локального каталога сборки, а `<h>` —
//! 12 знаков sha256 от имени этой машины и абсолютного пути каталога сборки. Связанные рабочие деревья
//! и другие клоны с той же настройкой получают разные каталоги; один каталог сборки уже сериализует
//! локальный замок сборки, а на машине копия и прогон идут под замком `<имя>-<h>.lock`. Каталоги под
//! `<testDir>/gate/` можно удалять в любой момент: следующая калитка соберёт заново.

use super::cargo_steps::{nextest_args, Scope};
use super::remote_script as script;
use super::runner::{build_env, read_lossy, tree_command, without_nextest_env};
use super::timed::{run_timed, Ended};
use super::{fail, start_fail, Fail, Gate};
use crate::git;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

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
            git::read(root, &["config", "--local", "--get", key])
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
fn here<T>(reason: &str) -> Option<T> {
    println!("test machine: {reason} — tests run here");
    None
}

/// Срок ожидания замка каталога машины, секунды: как у замка сборки.
fn lock_wait() -> String {
    crate::lock::Lock::wait_from_env(super::build_lock::WAIT_VAR, crate::commit::DEFAULT_TIMEOUT)
        .as_secs()
        .to_string()
}

/// Одноразовая метка прогона для отметок отказа: вывод cargo и тестов её не знает.
fn fresh_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    format!("{nanos:x}-{:x}", std::process::id())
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
        profile: Option<&str>,
        label: &str,
    ) -> Result<Option<PathBuf>, Fail> {
        let Some(machine) = Machine::read(&self.root)? else {
            return Ok(None);
        };
        if self.content_hash.is_none() {
            return Ok(here("the working tree is not an export"));
        }
        let Some(prepared) = self.remote_prepare(&machine, manifest)? else {
            return Ok(None);
        };
        self.remote_run(&machine, &prepared, scope, profile, label)
    }

    /// Проба, локальные сведения для сверки и копирование дерева.
    fn remote_prepare(&self, machine: &Machine, manifest: &Path) -> Result<Option<Prepared>, Fail> {
        let Ok(relative) = manifest.strip_prefix(&self.tree) else {
            return Ok(here("the manifest is outside the tree"));
        };
        let name = self
            .target
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| name.chars().all(path_char));
        let Some(name) = name else {
            return Ok(here("the build directory has no portable name"));
        };
        let name = format!("{name}-{}", self.build_identity()?);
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
                return Ok(here(&format!(
                    "{} on the test machine",
                    script::first_line(&log)
                )));
            }
            Ok(Ended::Exited(status)) if status.code().is_some_and(|code| code != 255) => {
                return Ok(here("the test machine cannot be prepared"));
            }
            _ => return Ok(here("the test machine is unreachable")),
        }
        let list = self.local_listing()?;
        let versions = self.local_versions()?;
        if !self.remote_copy(machine, &paths) {
            return Ok(here("the tree was not copied"));
        }
        Ok(Some(Prepared {
            manifest: PathBuf::from(&paths.tree).join(relative),
            paths,
            list,
            versions,
        }))
    }

    /// 12 знаков sha256 от имени этой машины и абсолютного пути каталога сборки: каталог на тестовой
    /// машине свой у каждого каталога сборки (рабочие деревья и клоны с общей настройкой не делят его).
    fn build_identity(&self) -> Result<String, Fail> {
        let host = fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
        let target = fs::canonicalize(&self.target).unwrap_or_else(|_| self.target.clone());
        let text = format!("{}\n{}", host.trim(), target.display());
        let unavailable =
            || start_fail("sha256sum is needed to name the directory on the test machine");
        let mut child = Command::new("sha256sum")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| unavailable())?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(text.as_bytes())
                .map_err(|_| unavailable())?;
        }
        let output = child.wait_with_output().map_err(|_| unavailable())?;
        let digest = String::from_utf8_lossy(&output.stdout);
        let short: String = digest.chars().take(12).collect();
        if short.len() == 12 && short.chars().all(|c| c.is_ascii_hexdigit()) {
            Ok(short)
        } else {
            Err(unavailable())
        }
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

    /// Копия дерева на машину: `rsync -rlt -c --delete` поверх того же ssh, сам `rsync` машины под её
    /// замком каталога (`--rsync-path`, `flock -o`). Времена файлов сохраняются — от них зависит
    /// инкрементальная сборка; бит исполнения (`-E`) тоже; `-c` сравнивает содержимое, а не размер и
    /// время: файл, испорченный на машине с тем же размером и временем, перекопируется, и отказ
    /// «tree differs» не повторится. Лишнее на машине удаляется.
    fn remote_copy(&self, machine: &Machine, paths: &Paths) -> bool {
        let mut shell = String::from("ssh");
        for option in SSH_OPTIONS {
            shell.push(' ');
            shell.push_str(option);
        }
        let mut rsync = Command::new("rsync");
        rsync
            .args(["-rlt", "-E", "-c", "--delete", "-e", &shell])
            .arg(format!(
                "--rsync-path=flock -o -w {} {} rsync",
                lock_wait(),
                paths.lock
            ))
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
        profile: Option<&str>,
        label: &str,
    ) -> Result<Option<PathBuf>, Fail> {
        let paths = &prepared.paths;
        let cargo: Vec<String> = nextest_args(prepared.manifest.as_os_str(), scope, profile)
            .iter()
            .map(|word| word.to_string_lossy().into_owned())
            .collect();
        let wait = lock_wait();
        let token = fresh_token();
        let words = [
            token.as_str(),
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
            return Ok(here("ssh did not start"));
        };
        let held = child.stdin.take();
        let status = child.wait();
        drop(held);
        let code = status.ok().and_then(|status| status.code());
        let text = read_lossy(&log);
        let refusal =
            |kind: (&str, i32)| code == Some(kind.1) && script::marked(&text, &token, kind.0);
        if refusal(script::TREE) {
            return Err(start_fail(
                "the tree on the test machine differs from the checked tree",
            ));
        }
        if refusal(script::VERSIONS_DIFFER) {
            let there =
                flat(script::after_mark(&text, &token, script::VERSIONS_DIFFER.0).trim_end());
            return Err(start_fail(format!(
                "tool versions on the test machine differ from the local ones — here: {}; there: {there}",
                flat(&prepared.versions)
            )));
        }
        if refusal(script::SETUP) {
            return Err(start_fail(
                "the test machine could not start the run: its directory, lock file or cargo is not usable",
            ));
        }
        if refusal(script::ENV_FILE) {
            return Err(start_fail(format!(
                "{ENV_KEY} is not readable or does not source on the test machine"
            )));
        }
        if refusal(script::BUSY) {
            return Ok(here(
                "the lock of the test machine directory is held by another run",
            ));
        }
        if code == Some(255) {
            return Ok(here("the connection to the test machine was lost"));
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

    #[test]
    fn no_host_means_no_machine_whatever_the_other_keys_say() {
        assert_eq!(
            Machine::from_values(None, Some("/d".to_owned()), Some("/e".to_owned())),
            Ok(None)
        );
        assert_eq!(Machine::from_values(None, None, None), Ok(None));
    }

    #[test]
    fn a_host_without_a_directory_is_refused_naming_the_missing_key() {
        let problem = Machine::from_values(Some("box".to_owned()), None, None).expect_err("отказ");
        assert!(problem.contains(DIR_KEY), "{problem}");
    }

    #[test]
    fn a_host_and_a_directory_make_a_machine() {
        let machine = Machine::from_values(
            Some("box".to_owned()),
            Some("/srv/dacc/".to_owned()),
            Some("/srv/env.sh".to_owned()),
        )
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
        let host = Machine::from_values(
            Some("-oProxyCommand=x".to_owned()),
            Some("/d".to_owned()),
            None,
        )
        .expect_err("отказ");
        assert!(host.contains(HOST_KEY), "{host}");
        for dir in ["relative/dir", "/with space", "/semi;colon", "/dollar$x"] {
            let problem = Machine::from_values(Some("box".to_owned()), Some(dir.to_owned()), None)
                .expect_err(dir);
            assert!(problem.contains(DIR_KEY), "{problem}");
        }
        let env = Machine::from_values(
            Some("box".to_owned()),
            Some("/d".to_owned()),
            Some("env.sh".to_owned()),
        )
        .expect_err("env");
        assert!(env.contains(ENV_KEY), "{env}");
    }
}
