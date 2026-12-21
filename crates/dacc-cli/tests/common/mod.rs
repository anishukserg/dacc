//! Временные репозитории для сценариев правил (решение 14).
//!
//! Репозиторий создаётся в каталоге сборки тестов, а не в TMPDIR: TMPDIR может
//! указывать внутрь чужого проекта. Дочерние git и инструмент запускаются без
//! переменных GIT_*: хук, запустивший тесты через калитку, передаёт их, и они
//! направили бы запись во временном репозитории в индекс коммита, ради которого
//! запущен хук.
//!
//! Окружение ребёнка задаётся явно, а не наследуется: глобальная и системная
//! настройки git заменены пустыми, DACC_EXECUTOR снят и выдаётся только через
//! `set_executor` или `tool_env`. Тесты не трогают окружение своего процесса:
//! параллельные потоки одного процесса увидели бы чужое значение.

// Каждый файл сценариев пользуется своей частью помощников.
#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 21 место на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 40 мест на 2026-12-15")]

pub mod extra_steps;
pub mod fake_cargo;
pub mod frozen;
pub mod gate_probe;
pub mod json;
pub mod records;
pub mod remote;
pub mod tier;
pub mod tools;
pub mod upgrade;

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Mutex;

/// Бинарь инструмента, собранный для этих тестов.
pub const BIN: &str = env!("CARGO_BIN_EXE_cargo-dacc");

/// Исходный текст члена с вызовом `check_crate!`: с корневым комментарием документации и без него.
pub const WITH_CALL: &str =
    "//! Member.\nmacro_rules! check_crate { () => {}; }\ncheck_crate!();\n";
pub const WITH_CALL_BARE: &str = "macro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

/// Итог запуска: код возврата и вывод.
pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Run {
    fn from(output: &Output) -> Run {
        Run {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// Последняя строка стандартного вывода — вердикт.
    pub fn verdict(&self) -> &str {
        self.stdout.lines().last().unwrap_or("")
    }

    /// Команда `rules` отвечает `RULES OK` с кодом 0.
    pub fn assert_rules_ok(&self) {
        assert_eq!(self.code, 0, "{}", self.output());
        assert!(self.verdict().starts_with("RULES OK"), "{}", self.output());
    }

    /// Весь вывод — для сообщения упавшего теста.
    pub fn output(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
    }
}

/// Временный репозиторий сценария. Каталог сценария удаляется, если сценарий
/// не упал; упавший остаётся для разбора.
pub struct TempRepo {
    case: PathBuf,
    pub(crate) root: PathBuf,
    /// Профиль допуска детей по умолчанию; `None` — переменная снята.
    executor: Mutex<Option<String>>,
    /// Версия инструмента детей (`DACC_TEST_TOOL_VERSION`); `None` — версия пакета.
    tool_version: Mutex<Option<String>>,
}

impl TempRepo {
    /// Пустой репозиторий с настроенным автором.
    pub fn new(name: &str) -> TempRepo {
        TempRepo::inside(name, "")
    }

    /// Репозиторий в подкаталоге `parent` каталога сценария: так проверяются
    /// фильтры путей, срабатывающие на имя родительского каталога.
    pub fn inside(name: &str, parent: &str) -> TempRepo {
        let case = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("dacc-cli")
            .join(format!("{name}-{}", std::process::id()));
        TempRepo::in_case(case, parent)
    }

    /// Репозиторий вне дерева репозитория тестов: в системном каталоге временных файлов. Каталог
    /// сборки тестов лежит внутри рабочего пространства DACC, и cargo в проекте-пакете без своего
    /// `[workspace]` нашёл бы его и отказал: пакет, «считающий себя членом чужого пространства».
    /// Настоящий проект лежит вне него, и сценарий, которому нужен cargo в таком проекте, тоже.
    pub fn outside_the_workspace(name: &str) -> TempRepo {
        let case = std::env::temp_dir().join(format!("dacc-cli-{name}-{}", std::process::id()));
        TempRepo::in_case(case, "")
    }

    fn in_case(case: PathBuf, parent: &str) -> TempRepo {
        let _ = fs::remove_dir_all(&case);
        let root = case.join(parent).join("repo");
        fs::create_dir_all(&root).expect("каталог сценария не создан");
        let repo = TempRepo {
            case,
            root,
            executor: Mutex::new(None),
            tool_version: Mutex::new(None),
        };
        tools::install_fake_deny(&repo.beside(tools::FAKE_TOOLS_DIR));
        repo.git(&["init", "-q"]);
        repo.git(&["config", "user.name", "selftest"]);
        repo.git(&["config", "user.email", "selftest@localhost"]);
        repo.git(&["config", "commit.gpgsign", "false"]);
        repo
    }

    /// Профиль допуска (`DACC_EXECUTOR`) для всех следующих детей: git, хуки и
    /// инструмент. Окружение самого теста не меняется.
    pub fn set_executor(&self, profile: &str) {
        *self.executor.lock().expect("замок профиля") = Some(profile.to_owned());
    }

    /// Версия инструмента для всех следующих детей (`DACC_TEST_TOOL_VERSION`, только отладочная
    /// сборка): сценарий, чьё дерево закрепляет `dacc-work` версии `version`, зовёт инструмент
    /// этой же версии, и сверка версии (ADR-2026-076) сходится. Окружение самого теста не меняется.
    pub fn set_tool_version(&self, version: &str) {
        *self.tool_version.lock().expect("замок версии") = Some(version.to_owned());
    }

    /// Ребёнок репозитория: чистое окружение и профиль по умолчанию.
    fn command(&self, program: &str) -> Command {
        let mut command = clean(program);
        command.env("PATH", self.path_with_fake_tools());
        if let Some(profile) = self.executor.lock().expect("замок профиля").as_deref() {
            command.env("DACC_EXECUTOR", profile);
        }
        if let Some(version) = self.tool_version.lock().expect("замок версии").as_deref()
        {
            command.env("DACC_TEST_TOOL_VERSION", version);
        }
        command
    }

    /// PATH теста с каталогом подставных инструментов впереди: на чистой машине
    /// без cargo-deny шаг deny полного яруса проходит так же, как с ним.
    pub fn path_with_fake_tools(&self) -> std::ffi::OsString {
        let mut dirs = vec![self.beside(tools::FAKE_TOOLS_DIR)];
        dirs.extend(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        ));
        std::env::join_paths(dirs).expect("PATH из каталогов без двоеточий")
    }

    /// PATH ребёнка со своим каталогом программ `dir` впереди: за ним подставные
    /// инструменты и PATH теста. Тест со своим PATH строит его только так.
    pub fn path_with(&self, dir: &Path) -> String {
        let mut dirs = vec![dir.to_path_buf()];
        dirs.extend(std::env::split_paths(&self.path_with_fake_tools()));
        std::env::join_paths(dirs)
            .expect("PATH из каталогов без двоеточий")
            .to_string_lossy()
            .into_owned()
    }

    pub fn path(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }

    /// Файл в рабочем дереве; каталоги создаются.
    pub fn write(&self, relative: &str, text: &str) {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().expect("у файла есть каталог")).expect("каталог файла");
        fs::write(path, text).expect("файл не записан");
    }

    /// Исполняемый файл в рабочем дереве.
    pub fn executable(&self, relative: &str, text: &str) {
        self.write(relative, text);
        let path = self.path(relative);
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("права не выставлены");
    }

    /// Хук commit-msg в `hooks/`, подключённый как `core.hooksPath`: коммит судит инструмент.
    pub fn install_commit_msg_hook(&self) {
        self.executable(
            "hooks/commit-msg",
            &format!("#!/bin/sh\nexec '{BIN}' hook commit-msg \"$1\"\n"),
        );
        self.git(&["config", "core.hooksPath", "hooks"]);
    }

    /// Файл вне рабочего дерева — например, сообщение коммита.
    pub fn outside(&self, name: &str, text: &str) -> PathBuf {
        let path = self.case.join(name);
        fs::write(&path, text).expect("файл не записан");
        path
    }

    /// git в репозитории; тест падает, если git отказал.
    pub fn git(&self, args: &[&str]) -> String {
        let output = self
            .command("git")
            .current_dir(&self.root)
            .args(args)
            .output()
            .expect("git не запустился");
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    /// Код возврата git без проверки успеха.
    pub fn git_code(&self, args: &[&str]) -> i32 {
        self.command("git")
            .current_dir(&self.root)
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("git не запустился")
            .code()
            .unwrap_or(-1)
    }

    /// Вложенный репозиторий в каталоге `dir`: файл внутри и, если `committed`,
    /// один его собственный коммит. С коммитом `git add` молча записал бы
    /// ссылку на чужой коммит (gitlink); без коммита он упал бы сам.
    pub fn nested_repository(&self, dir: &str, committed: bool) {
        self.write(&format!("{dir}/file.txt"), "чужое\n");
        self.git(&["-C", dir, "init", "-q"]);
        if committed {
            self.git(&["-C", dir, "config", "user.name", "selftest"]);
            self.git(&["-C", dir, "config", "user.email", "selftest@localhost"]);
            self.git(&["-C", dir, "add", "-A"]);
            self.git(&["-C", dir, "commit", "-q", "-m", "чужой коммит"]);
        }
    }

    /// Коммит всего рабочего дерева с трейлером работы; сообщение проходит
    /// хук commit-msg репозитория. Без правок коммит пуст: приземляемый коммит
    /// после записи проверки может не нести содержания (ADR-2026-079).
    pub fn commit_work(&self, subject: &str, work: &str) {
        let trailer = format!("Dacc-Work: {work}");
        self.git(&["add", "-A"]);
        self.git(&[
            "commit",
            "--allow-empty",
            "-q",
            "-m",
            subject,
            "-m",
            &trailer,
        ]);
    }

    /// Инструмент в корне репозитория.
    pub fn tool(&self, args: &[&str]) -> Run {
        self.tool_with_input(args, "")
    }

    /// Инструмент в корне репозитория со стандартным вводом.
    pub fn tool_with_input(&self, args: &[&str], input: &str) -> Run {
        self.tool_run(args, input, &[])
    }

    /// Инструмент в корне репозитория со стандартным вводом и явным окружением
    /// ребёнка, например `("LC_ALL", "C")` для хука.
    pub fn tool_with_input_env(&self, args: &[&str], input: &str, env: &[(&str, &str)]) -> Run {
        self.tool_run(args, input, env)
    }

    /// Инструмент в корне репозитория с явным окружением ребёнка: `env`
    /// перекрывает умолчания, например `("DACC_EXECUTOR", "a-full")`.
    pub fn tool_env(&self, args: &[&str], env: &[(&str, &str)]) -> Run {
        self.tool_run(args, "", env)
    }

    fn tool_run(&self, args: &[&str], input: &str, env: &[(&str, &str)]) -> Run {
        let mut child = self
            .command(BIN)
            .envs(env.iter().copied())
            .current_dir(&self.root)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("инструмент не запустился");
        child
            .stdin
            .take()
            .expect("стандартный ввод")
            .write_all(input.as_bytes())
            .expect("ввод не передан");
        let run = Run::from(&child.wait_with_output().expect("инструмент не завершился"));
        // Свой PATH тест задаёт, чтобы проверить отказ без инструмента; без него отказ
        // калитки «cargo-nextest не установлен» — не предмет сценария.
        if !env.iter().any(|(key, _)| *key == "PATH") {
            tools::refuse_if_missing("cargo-nextest", &run.output());
        }
        run
    }

    /// Путь рядом с рабочим деревом, в каталоге сценария: связанная рабочая
    /// копия обязана лежать вне дерева репозитория.
    pub fn beside(&self, name: &str) -> PathBuf {
        self.case.join(name)
    }

    /// Программа в корне репозитория со стандартным вводом и PATH из системных
    /// каталогов: хук на sh и git проверяется там, где cargo нет вовсе.
    pub fn system_program(&self, program: &str, args: &[&str], input: &str) -> Run {
        let mut child = clean(program)
            .env("PATH", "/usr/bin:/bin")
            .current_dir(&self.root)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("программа не запустилась");
        child
            .stdin
            .take()
            .expect("стандартный ввод")
            .write_all(input.as_bytes())
            .expect("ввод не передан");
        Run::from(&child.wait_with_output().expect("программа не завершилась"))
    }

    /// Инструмент в заданном каталоге: связанная рабочая копия — не корень
    /// репозитория.
    pub fn tool_in(&self, dir: &Path, args: &[&str]) -> Run {
        let output = self
            .command(BIN)
            .current_dir(dir)
            .args(args)
            .output()
            .expect("инструмент не запустился");
        let run = Run::from(&output);
        tools::refuse_if_missing("cargo-nextest", &run.output());
        run
    }
}

impl Drop for TempRepo {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = fs::remove_dir_all(&self.case);
        }
    }
}

/// Инструмент в каталоге `dir` с явным окружением: `env` добавляет переменные
/// ребёнку, а CARGO_TARGET_DIR родителя снят — каталог сборки пробы выбирает
/// проект, а не среда, в которой идёт сам прогон тестов (мутации гоняются с
/// заданным CARGO_TARGET_DIR). Каталог не обязан быть репозиторием.
pub fn tool_at(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Run {
    let output = clean(BIN)
        .env_remove("CARGO_TARGET_DIR")
        .envs(env.iter().copied())
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("инструмент не запустился");
    Run::from(&output)
}

/// Версия Rust проекта-пробы: её минимальная версия и закреплённый тулчейн.
/// Ярус msrv калитки запускает `cargo +<версия>`, поэтому версия должна быть
/// установлена — это тулчейн самого проекта (`rust-toolchain.toml`), ровно он
/// есть у каждого, кто гоняет эти тесты. Менять вместе с пином проекта.
macro_rules! probe_rust {
    () => {
        "1.99.1"
    };
}

pub const PROBE_RUST: &str = probe_rust!();

/// Файлы минимального крейта, на котором полный ярус калитки проходит:
/// объявленные лицензия и минимальная версия, закреплённый тулчейн, пустая
/// библиотека, пол doctest 0 и политика зависимостей без зависимостей. Пустой
/// `[workspace]` изолирует крейт от рабочего пространства репозитория тестов.
/// Тулчейн закреплён файлом, как у настоящего проекта: без него каталог
/// сборки вне дерева репозитория отдал бы пробу тулчейну по умолчанию, а тот
/// может быть старше её минимальной версии.
pub fn minimal_crate_files() -> [(&'static str, &'static str); 6] {
    [
        (
            "Cargo.toml",
            concat!(
                "[package]\nname = \"probe\"\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"",
                probe_rust!(),
                "\"\nlicense = \"MIT\"\n\n[lib]\npath = \"src/lib.rs\"\n\n[workspace]\n"
            ),
        ),
        (
            "rust-toolchain.toml",
            concat!("[toolchain]\nchannel = \"", probe_rust!(), "\"\n"),
        ),
        ("src/lib.rs", "//! Probe crate for the full gate.\n"),
        (
            "Cargo.lock",
            "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"probe\"\nversion = \"0.1.0\"\n",
        ),
        ("dacc.toml", "doctest_floor = \"0\"\n"),
        (
            "deny.toml",
            "[advisories]\nyanked = \"deny\"\n\n[licenses]\nallow = [\"MIT\", \"Apache-2.0\", \"Unicode-3.0\"]\n\n[bans]\nmultiple-versions = \"deny\"\nwildcards = \"deny\"\nallow-wildcard-paths = true\n\n[sources]\nunknown-registry = \"deny\"\nunknown-git = \"deny\"\n",
        ),
    ]
}

/// Команда с явным окружением: без переменных GIT_* родительского процесса,
/// без DACC_EXECUTOR и DACC_JOURNAL_LOCK_WAIT, с пустыми глобальной и системной настройками git —
/// ~/.gitconfig разработчика (хуки, шаблоны, ветка по умолчанию) не влияет на
/// сценарии.
pub fn clean(program: &str) -> Command {
    let mut command = Command::new(program);
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            command.env_remove(key);
        }
    }
    // Версию инструмента подменяет только тест, который это объявил (`tool_env`): окружение
    // разработчика не должно менять сверку версии во всех сценариях.
    command
        .env_remove("DACC_EXECUTOR")
        .env_remove("DACC_COMMIT_TIER")
        .env_remove("DACC_JOURNAL_LOCK_WAIT")
        .env_remove("DACC_TEST_TOOL_VERSION")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1");
    command
}
