//! Подставной `cargo` для сценариев раннера: скрипт в каталоге сценария, который
//! первым стоит в PATH инструмента. Он отвечает на `cargo metadata` заданным
//! каталогом сборки, записывает аргументы и окружение последнего запуска и
//! ведёт себя по режиму: успех, код 3, смерть по сигналу, вывод без структуры.
//! Так проверяется то, что настоящий cargo не даёт сделать надёжно, — точный
//! argv, гигиена окружения, сигнал, код N и провал без причины в журнале.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 6 мест на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 12 мест на 2026-12-15")]

use super::{clean, tool_at, Run, TempRepo, BIN};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};

const SCRIPT: &str = r#"#!/bin/sh
if [ "$1" = metadata ]; then
  { for a in "$@"; do printf '%s\n' "$a"; done; } > "$FAKE_RECORD.metadata"
  case "$FAKE_MODE" in
    no-tree)
      echo "error: could not find \`Cargo.toml\` in the tree or any parent directory" >&2
      exit 101
      ;;
    bad-json)
      echo "this is not json"
      exit 0
      ;;
  esac
  printf '{"packages":[],"target_directory":"%s"}\n' "$FAKE_TARGET"
  exit 0
fi
{
  for a in "$@"; do printf 'arg=%s\n' "$a"; done
  printf 'env GIT_DIR=%s\n' "${GIT_DIR-unset}"
  printf 'env GIT_INDEX_FILE=%s\n' "${GIT_INDEX_FILE-unset}"
  printf 'env DACC_COMMIT_TIER=%s\n' "${DACC_COMMIT_TIER-unset}"
  printf 'env RUSTUP_AUTO_INSTALL=%s\n' "${RUSTUP_AUTO_INSTALL-unset}"
  printf 'env RUSTUP_TOOLCHAIN=%s\n' "${RUSTUP_TOOLCHAIN-unset}"
  printf 'env CARGO_TARGET_DIR=%s\n' "${CARGO_TARGET_DIR-unset}"
  printf 'cwd=%s\n' "$(pwd -P)"
} > "$FAKE_RECORD"
echo "line to stdout"
echo "line to stderr" >&2
case "$FAKE_MODE" in
  exit3)
    echo "something broke and nobody can say what"
    exit 3
    ;;
  signal)
    kill -9 $$
    ;;
  slow)
    sleep 1
    ;;
  hang)
    sleep 30
    ;;
  emit)
    # Готовый вывод из файла: строка за строкой встроенными командами оболочки,
    # чтобы сценарий с PATH из одного подставного каталога тоже работал.
    while IFS= read -r line; do printf '%s\n' "$line"; done < "$FAKE_OUTPUT"
    exit "${FAKE_EXIT:-0}"
    ;;
esac
exit 0
"#;

/// Подставной `cargo-nextest`: отвечает на `--version`, как установленный.
const NEXTEST_STUB: &str = "#!/bin/sh\necho 'cargo-nextest 0.0.0'\n";

/// Подставной cargo одного сценария.
pub struct FakeCargo {
    bin: PathBuf,
    /// Каталог сборки, который подставной `cargo metadata` называет проекту.
    pub(crate) target: PathBuf,
    record: PathBuf,
}

impl FakeCargo {
    /// Скрипт и пути записи в каталоге сценария `repo`.
    pub fn new(repo: &TempRepo) -> FakeCargo {
        let bin = repo.beside("fake-bin");
        fs::create_dir_all(&bin).expect("каталог подставного cargo");
        let script = bin.join("cargo");
        fs::write(&script, SCRIPT).expect("скрипт подставного cargo");
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("права скрипта");
        FakeCargo {
            bin,
            target: repo.beside("fake-target"),
            record: repo.beside("fake-record"),
        }
    }

    /// Ставит подставной `cargo-nextest` рядом с подставным cargo.
    pub fn install_nextest(&self) {
        let stub = self.bin.join("cargo-nextest");
        fs::write(&stub, NEXTEST_STUB).expect("скрипт подставного cargo-nextest");
        fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).expect("права скрипта");
    }

    /// PATH из одного подставного каталога: чужой `cargo-nextest` хозяина
    /// машины не виден, установлен ли nextest, решает `install_nextest`.
    pub fn only_path(&self) -> String {
        self.bin.display().to_string()
    }

    /// Окружение подставного cargo: PATH с ним впереди и пути сценария.
    fn base_env(&self, mode: &str) -> Vec<(&'static str, String)> {
        vec![
            (
                "PATH",
                format!(
                    "{}:{}",
                    self.bin.display(),
                    std::env::var("PATH").unwrap_or_default()
                ),
            ),
            ("FAKE_MODE", mode.to_owned()),
            ("FAKE_TARGET", self.target.display().to_string()),
            ("FAKE_RECORD", self.record.display().to_string()),
        ]
    }

    /// Инструмент в `dir` с подставным cargo впереди PATH; `mode` выбирает
    /// поведение скрипта, `extra` добавляет переменные ребёнку.
    pub fn tool(&self, dir: &Path, args: &[&str], mode: &str, extra: &[(&str, &str)]) -> Run {
        let own = self.base_env(mode);
        let mut env: Vec<(&str, &str)> = own.iter().map(|(k, v)| (*k, v.as_str())).collect();
        env.extend_from_slice(extra);
        tool_at(dir, args, &env)
    }

    /// Инструмент, запущенный и не дождавшийся: потоки перехвачены, процесс —
    /// лидер своей группы, чтобы [`kill_group`] убил и подставной cargo.
    pub fn spawn(&self, dir: &Path, args: &[&str], mode: &str) -> Child {
        clean(BIN)
            .env_remove("CARGO_TARGET_DIR")
            .envs(self.base_env(mode))
            .current_dir(dir)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .spawn()
            .expect("инструмент не запустился")
    }

    /// Файл под каталогом сборки (каталоги созданы). `old` — время изменения в начале эпохи: запись
    /// старше любого окна чистки (работа w-build-dir-sweep).
    pub fn seed(&self, rel: &str, old: bool) -> PathBuf {
        let path = self.target.join(rel);
        fs::create_dir_all(path.parent().expect("у файла есть каталог")).expect("каталог файла");
        fs::write(&path, "x").expect("файл не записан");
        if old {
            fs::File::open(&path)
                .and_then(|file| file.set_modified(std::time::UNIX_EPOCH))
                .expect("время не выставлено");
        }
        path
    }

    /// Каталог под каталогом сборки.
    pub fn seed_dir(&self, rel: &str) {
        fs::create_dir_all(self.target.join(rel)).expect("каталог не создан");
    }

    /// Снимает запись под каталогом сборки: файл или каталог со всем внутри.
    pub fn remove(&self, rel: &str) {
        let path = self.target.join(rel);
        let _ = fs::remove_file(&path).or_else(|_| fs::remove_dir_all(&path));
    }

    /// Ссылка `rel` под каталогом сборки на `to`.
    pub fn link(&self, rel: &str, to: &Path) {
        std::os::unix::fs::symlink(to, self.target.join(rel)).expect("ссылка не создана");
    }

    /// Строки записи последнего запуска cargo (не `metadata`): `arg=…`, `env …`,
    /// `cwd=…`.
    pub fn record(&self) -> Vec<String> {
        read_lines(&self.record)
    }

    /// Аргументы последнего `cargo metadata`, по одному в строке.
    pub fn metadata_args(&self) -> Vec<String> {
        let mut path = self.record.clone().into_os_string();
        path.push(".metadata");
        read_lines(Path::new(&path))
    }

    /// Аргументы последнего запуска cargo: значения строк `arg=`.
    pub fn args(&self) -> Vec<String> {
        self.record()
            .iter()
            .filter_map(|line| line.strip_prefix("arg=").map(str::to_owned))
            .collect()
    }

    /// Значение записанной переменной окружения последнего запуска.
    pub fn env(&self, name: &str) -> String {
        let prefix = format!("env {name}=");
        self.record()
            .iter()
            .find_map(|line| line.strip_prefix(&prefix).map(str::to_owned))
            .unwrap_or_else(|| panic!("в записи нет переменной {name}"))
    }

    /// Журналы раннера в каталоге сборки: пути файлов `dacc-run/*.log` по имени.
    pub fn logs(&self) -> Vec<PathBuf> {
        let mut logs: Vec<PathBuf> = fs::read_dir(self.target.join("dacc-run"))
            .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
            .unwrap_or_default();
        logs.sort();
        logs
    }
}

fn read_lines(path: &Path) -> Vec<String> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Убивает процесс и всю его группу: подставной cargo не должен пережить сценарий.
pub fn kill_group(child: &mut Child) {
    let _ = std::process::Command::new("kill")
        .args(["-KILL", "--", &format!("-{}", child.id())])
        .status();
    let _ = child.wait();
}
