//! Подставная тестовая машина для сценариев удалённого шага тестов (решение 85, работа
//! w-remote-tests): `ssh` в своём каталоге отбрасывает опции и адрес и исполняет остаток через
//! `sh -c`, поэтому настоящий `rsync` поверх него работает, а «машина» — каталог рядом с
//! репозиторием. Подмены лежат в `beside("bin")`, а не в каталоге подставных инструментов: он в PATH
//! всех детей `TempRepo`, и ssh там ломал бы чужие сценарии.

use super::gate_probe::{probe, script, FAKE_NEXTEST};
use super::tools::which;
use super::{Run, TempRepo};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::Command;

/// Имя «машины» в настройке: уникальная строка, по которой ищутся утечки в записи.
pub(crate) const HOST: &str = "unique-test-machine-7f3a9c";

/// Подставной `ssh`: пишет свои слова в `CALL_LOG` одной строкой; `FAKE_SSH_DOWN` — машина
/// недоступна (выход 255), как у настоящего ssh.
const FAKE_SSH: &str = r#"#!/bin/sh
printf 'ssh %s\n' "$(printf '%s ' "$@" | tr '\n' ' ')" >> "$CALL_LOG"
if [ -n "$FAKE_SSH_DOWN" ]; then exit 255; fi
while [ "$1" = -o ]; do shift 2; done
shift
exec sh -c "$*"
"#;

/// Подставной `cargo`: на `nextest run` пишет каталог сборки, каталог запуска и слова, окружение
/// nextest — в `ENV_LOG`, и отказывает, чтобы калитка остановилась сразу за шагом тестов.
const FAKE_CARGO: &str = r#"#!/bin/sh
case "$1" in
--version) echo "cargo 0.0.0-fake"; exit 0;;
nextest)
    if [ "$2" = --version ]; then echo "cargo-nextest 0.0.0-fake"; exit 0; fi
    printf 'cargo %s|%s|%s\n' "$CARGO_TARGET_DIR" "$(pwd)" "$*" >> "$CALL_LOG"
    env | grep -E '^(__)?NEXTEST' | sort > "$ENV_LOG"
    exit 1;;
esac
exit 0
"#;

/// Репозиторий-проба, его выгрузка (дерево без `.git` и `target`, как у хука) и подмены.
pub(crate) struct Fixture {
    pub(crate) repo: TempRepo,
    pub(crate) export: PathBuf,
    pub(crate) machine: PathBuf,
    pub(crate) bin: PathBuf,
    calls: PathBuf,
    env_log: PathBuf,
}

impl Fixture {
    pub(crate) fn new(name: &str) -> Fixture {
        let repo = probe(name, "", &[], "");
        repo.executable("tool.sh", "#!/bin/sh\nexit 0\n");
        symlink("src/lib.rs", repo.path("lib-link")).expect("ссылка");
        let bin = repo.beside("bin");
        fs::create_dir_all(&bin).expect("каталог подмены");
        script(&bin.join("cargo"), FAKE_CARGO);
        script(&bin.join("cargo-nextest"), FAKE_NEXTEST);
        script(&bin.join("rustc"), "#!/bin/sh\necho 'rustc 1.0.0-fake'\n");
        script(&bin.join("ssh"), FAKE_SSH);
        let export = repo.beside("export");
        fs::create_dir_all(&export).expect("каталог выгрузки");
        let copy = Command::new("sh")
            .args([
                "-c",
                "cd \"$1\" && tar --exclude=./.git --exclude=./target -cf - . | tar -xf - -C \"$2\"",
                "sh",
            ])
            .arg(&repo.root)
            .arg(&export)
            .status()
            .expect("tar");
        assert!(copy.success(), "выгрузка не скопирована");
        let machine = repo.beside("machine");
        fs::create_dir_all(&machine).expect("каталог машины");
        let calls = repo.outside("calls.log", "");
        let env_log = repo.outside("env.log", "");
        Fixture {
            repo,
            export,
            machine,
            bin,
            calls,
            env_log,
        }
    }

    /// Назначает машину настройкой клона; каталог — рядом с репозиторием.
    pub(crate) fn assign(&self) {
        self.repo.git(&["config", "dacc.testHost", HOST]);
        self.repo.git(&[
            "config",
            "dacc.testDir",
            self.machine.to_str().expect("путь"),
        ]);
    }

    /// `rsync`, который после настоящей копии портит файл в дереве машины, если задан `TAMPER`.
    pub(crate) fn tampering_rsync(&self) {
        let real = which("rsync");
        let text = format!(
            "#!/bin/sh\n{} \"$@\" || exit $?\nfor last; do :; done\ndest=${{last#*:}}\nif [ -n \"$TAMPER\" ]; then echo tamper >> \"${{dest}}src/lib.rs\"; fi\n",
            real.display()
        );
        script(&self.bin.join("rsync"), &text);
    }

    /// Калитка над выгрузкой с хешем содержимого (как у хука); `env` — добавка к окружению.
    pub(crate) fn gate(&self, env: &[(&str, &str)]) -> Run {
        let export = self.export.to_str().expect("путь");
        self.run(&["gate", "--content-hash", "0123abcd", export], env)
    }

    /// Калитка над рабочим деревом: без хеша содержимого.
    pub(crate) fn gate_working_tree(&self, env: &[(&str, &str)]) -> Run {
        self.run(&["gate"], env)
    }

    fn run(&self, args: &[&str], env: &[(&str, &str)]) -> Run {
        let path = self.repo.path_with(&self.bin);
        let mut all = vec![
            ("PATH", path.as_str()),
            ("CALL_LOG", self.calls.to_str().expect("путь")),
            ("ENV_LOG", self.env_log.to_str().expect("путь")),
            ("NEXTEST_PROFILE", "ci"),
        ];
        all.extend_from_slice(env);
        self.repo.tool_env(args, &all)
    }

    /// Журнал вызовов подмен.
    pub(crate) fn calls(&self) -> String {
        fs::read_to_string(&self.calls).expect("журнал вызовов")
    }

    /// Переменные nextest, которые увидел `cargo nextest run`.
    pub(crate) fn nextest_env(&self) -> String {
        fs::read_to_string(&self.env_log).expect("окружение")
    }

    /// Строки журнала с префиксом `prefix`.
    pub(crate) fn lines(&self, prefix: &str) -> Vec<String> {
        self.calls()
            .lines()
            .filter(|line| line.starts_with(prefix))
            .map(str::to_owned)
            .collect()
    }
}

/// Слова после пути манифеста в строке `cargo <каталог сборки>|<каталог>|<слова>`.
pub(crate) fn words_after_the_manifest(line: &str) -> Vec<String> {
    let words = line.rsplit('|').next().expect("слова");
    let words: Vec<&str> = words.split_whitespace().collect();
    let at = words
        .iter()
        .position(|word| *word == "--manifest-path")
        .expect("манифест назван");
    words
        .iter()
        .skip(at)
        .skip(2)
        .map(|word| (*word).to_owned())
        .collect()
}

/// Перечень каталога для сравнения: путь, тип и время изменения каждого файла, путь и цель каждой
/// ссылки (время ссылки `rsync` не переносит), затем файлы с битом исполнения.
pub(crate) fn listing(dir: &std::path::Path) -> String {
    let out = Command::new("sh")
        .args([
            "-c",
            "cd \"$1\" && { find . -type f -printf '%p %y %T@\\n'; find . -type l -printf '%p %y %l\\n'; } | LC_ALL=C sort; find . -type f -perm /111 | LC_ALL=C sort",
            "sh",
        ])
        .arg(dir)
        .output()
        .expect("перечень");
    String::from_utf8_lossy(&out.stdout).into_owned()
}
