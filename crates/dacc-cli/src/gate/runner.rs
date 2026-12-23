//! Запуск процессов калитки: cargo в дереве, журнал шага и показ отказа.

use super::{fail, start_fail, Fail, Gate};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

/// Сколько строк ошибок из журнала шага показывать при отказе.
const ERROR_LINES: usize = 40;

/// Сколько последних строк журнала шага показывать при отказе.
const TAIL_LINES: usize = 12;

/// cargo в каталоге `dir` с каталогом сборки `build`. Отсутствующий тулчейн —
/// отказ, а не загрузка внутри хука.
pub fn cargo_command(dir: &Path, build: &Path) -> Command {
    let mut command = tree_command("cargo", dir);
    build_env(&mut command, build);
    command
}

/// Окружение сборки калитки: каталог сборки дерева, запрет загрузки тулчейна и
/// вывод без цвета. Его получают и cargo-шаги, и добавочные шаги проекта: шаг,
/// зовущий cargo через скрипт, собирает в каталог дерева калитки, а не в чужой.
pub(crate) fn build_env(command: &mut Command, build: &Path) {
    command
        .env("CARGO_TARGET_DIR", build)
        .env("RUSTUP_AUTO_INSTALL", "0");
    no_color(command);
}

/// Вывод без цвета: цвет снят у источника, потому что журналы шагов читают разборы калитки
/// (заголовок `Doc-tests` журнала атак), и ANSI в них — отказ на неизменном дереве.
/// Переменная окружения старше `[term] color` конфигурации cargo. Эту одну переменную
/// получает и `gate_command` проекта: каталог сборки и запрет тулчейна у него свои.
pub(crate) fn no_color(command: &mut Command) {
    command.env("CARGO_TERM_COLOR", "never");
}

/// Имена переменных окружения шага тестов, которых процессу нет места унаследовать: профиль,
/// повторы и служебные переменные nextest. По префиксу; список общий у локального прогона
/// (`without_nextest_env`) и у прогона на тестовой машине (`remote_script`).
pub(crate) const NEXTEST_ENV: [&str; 2] = ["NEXTEST", "__NEXTEST"];

/// Имена переменных, которых нет у процессов калитки в дереве: все `GIT_*` хука и `RUSTUP_TOOLCHAIN*`.
/// По префиксу; список общий у `tree_command` и у прогона на тестовой машине. К ним добавляется
/// `DACC_COMMIT_TIER` ([`crate::hooks::tier::COMMIT_TIER_ENV`]).
pub(crate) const TREE_ENV: [&str; 2] = ["GIT_", "RUSTUP_TOOLCHAIN"];

/// Программа, запускаемая калиткой в каталоге `dir`, с гигиеной окружения.
///
/// Переменные GIT_* хука снимаются: иначе запись дочернего git ушла бы в индекс
/// коммита, ради которого запущен хук. RUSTUP_TOOLCHAIN тоже: rustup передаёт
/// её всем дочерним процессам `cargo run` хука, и она перекрыла бы
/// `rust-toolchain.toml` дерева — коммит, меняющий тулчейн, проверялся бы
/// старым. И `DACC_COMMIT_TIER`: это просьба хуку, а не калитке.
pub(crate) fn tree_command(program: &str, dir: &Path) -> Command {
    let mut command = Command::new(program);
    command.current_dir(dir);
    remove_prefixed(&mut command, &TREE_ENV);
    // Просьба `--commit-tier` адресована хуку (ADR-2026-077): ниже калитки,
    // в тестах проекта и во вложенных хуках, она означала бы чужой коммит.
    command.env_remove(crate::hooks::tier::COMMIT_TIER_ENV);
    command
}

/// Снимает с команды переменные окружения, имя которых начинается с одного из `prefixes`.
fn remove_prefixed(command: &mut Command, prefixes: &[&str]) {
    for (key, _) in std::env::vars_os() {
        let name = key.to_string_lossy();
        if prefixes.iter().any(|prefix| name.starts_with(prefix)) {
            command.env_remove(key);
        }
    }
}

/// Снимает с команды все переменные nextest: `NEXTEST*` и `__NEXTEST*`. Окружение
/// выбирает профиль (`NEXTEST_PROFILE`), повторы, уровни вывода и формат
/// сообщений, а `cargo nextest run` выставляет их и процессам тестов, поэтому
/// вложенный прогон — калитка внутри теста под nextest — унаследовал бы профиль и
/// настройки чужого прогона. Один механизм вместо флага на каждую переменную
/// (решение 74): вердикт дерева задают флаги шага и настройка самого дерева.
pub(crate) fn without_nextest_env(command: &mut Command) -> &mut Command {
    remove_prefixed(command, &NEXTEST_ENV);
    command
}

/// Установлена ли программа: она запускается и отвечает на `--version`.
pub fn installed(program: &str) -> bool {
    Command::new(program)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// Содержимое файла как текст; нечитаемый файл — пустая строка.
pub fn read_lossy(path: &Path) -> String {
    fs::read(path)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default()
}

impl Gate {
    /// cargo из дерева с каталогом сборки `build`.
    pub(super) fn cargo(&self, build: &Path) -> Command {
        cargo_command(&self.tree, build)
    }

    /// Каталог сборки рядом с основным: `target/gate-<суффикс>`.
    pub(super) fn build_dir(&self, suffix: &str) -> PathBuf {
        let mut name = self.target.clone().into_os_string();
        name.push("-");
        name.push(suffix);
        PathBuf::from(name)
    }

    /// Запускает шаг с выводом в журнал; при отказе показывает строки ошибок и
    /// хвост журнала. Возвращает путь журнала.
    pub(super) fn cargo_step(
        &mut self,
        label: &str,
        step: &str,
        command: &mut Command,
    ) -> Result<PathBuf, Fail> {
        let log = self.target.join(format!("{step}.log"));
        // Общий замок каталога сборки — с запуска cargo до записи журнала; отпущен до чистки конца прогона.
        // Шаг без JSON журнала не пишет и в чистку не попадает: замок и `dacc-sweep/` ему не нужны.
        let digest = shows_digest(step);
        let building = digest.then(|| Self::hold_build(command)).flatten();
        let status = run_logged(command, &log)?;
        if digest {
            self.note_build(command, &log);
        }
        drop(building);
        if !status.success() {
            show_failure(step, &log);
            let code = status
                .code()
                .map_or_else(|| "signal".to_owned(), |code| code.to_string());
            return Err(fail(format!("{label} (code {code})")));
        }
        self.passed += 1;
        Ok(log)
    }
}

/// Запускает команду с выводом в журнал `log`.
pub(crate) fn run_logged(command: &mut Command, log: &Path) -> Result<ExitStatus, Fail> {
    let not_opened =
        |error: std::io::Error| start_fail(format!("log {} not opened: {error}", log.display()));
    let out = File::create(log).map_err(not_opened)?;
    let err = out.try_clone().map_err(not_opened)?;
    command
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err)
        .status()
        .map_err(|error| {
            start_fail(format!(
                "{} did not start: {error}",
                command.get_program().to_string_lossy()
            ))
        })
}

/// Шаги с структурным журналом: они получают `--message-format=json`, и отказ
/// показывает digest ридера (решение 71, w-gate-diag) — код, главный спан и
/// заголовок каждой различной ошибки, повторы и каскад счётчиком, упавшие
/// тесты по именам, число подавленного и путь к полному журналу.
const STRUCTURED: [&str; 5] = ["clippy", "test", "doc", "msrv-check", "journal-check"];

/// Показывает ли отказ шага `step` digest. Остальные шаги — окно строк:
/// атаки и проба кодов (журнал считает калитка, а нужная строка — «Some expected
/// error codes were not found», не ошибка компиляции), `cargo fmt --check`
/// (`Diff in …`), `cargo deny` (его заголовки `error[rejected]: …` ридер
/// принял бы, но потерял бы крейт и лицензию рядом) и команда проекта (её
/// формат калитка не знает).
pub(super) fn shows_digest(step: &str) -> bool {
    STRUCTURED.contains(&step)
}

/// Отказ шага: digest у структурных шагов; окно строк у остальных и у
/// структурного шага, чей журнал ридеру нечего сказать (процесс убит до первой
/// ошибки).
pub(super) fn show_failure(step: &str, log: &Path) {
    let structured = shows_digest(step);
    if structured && crate::access::show_log(log) {
        return;
    }
    show_window(log, structured);
}

/// Строки журнала, которые окно показывает. В структурном журнале строки-объекты
/// JSON cargo — сырые диагностики и артефакты — не человеку, их читает ридер, и
/// окно их пропускает. Журнал остальных шагов — вывод команды как есть: команда
/// проекта, печатающая JSON, должна его показать.
fn window_lines(text: &str, structured: bool) -> Vec<&str> {
    text.lines()
        .filter(|line| !structured || !line.starts_with("{\"reason\":"))
        .collect()
}

/// Строки ошибок, затем хвост журнала и путь к нему.
fn show_window(log: &Path, structured: bool) {
    let text = read_lossy(log);
    let lines = window_lines(&text, structured);
    for line in lines
        .iter()
        .filter(|line| is_error_line(line))
        .take(ERROR_LINES)
    {
        println!("{line}");
    }
    for line in &lines[lines.len().saturating_sub(TAIL_LINES)..] {
        println!("{line}");
    }
    println!("full output: {}", log.display());
}

/// Строка журнала cargo, которую стоит показать при отказе шага.
fn is_error_line(line: &str) -> bool {
    let tagged = ["error", "warning", "bug"].into_iter().any(|kind| {
        let Some(rest) = line.strip_prefix(kind) else {
            return false;
        };
        let rest = match rest.strip_prefix('[') {
            Some(code) => match code.split_once(']') {
                Some((code, rest))
                    if !code.is_empty()
                        && code
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') =>
                {
                    rest
                }
                _ => return false,
            },
            None => rest,
        };
        rest.starts_with(':')
    });
    tagged
        || (line.starts_with("test ") && line.ends_with(" FAILED"))
        || line.starts_with("---- ")
        || line.starts_with("Diff in ")
        || line.starts_with("Some expected error codes")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_json_steps_show_a_digest() {
        for step in ["clippy", "test", "doc", "msrv-check", "journal-check"] {
            assert!(shows_digest(step), "{step}");
        }
        // Атаки и проба кодов, форматирование, deny, команда проекта: окно.
        for step in [
            "attacks",
            "msrv-attacks",
            "probe",
            "msrv-probe",
            "fmt",
            "deny",
            "project",
        ] {
            assert!(!shows_digest(step), "{step}");
        }
    }

    #[test]
    fn the_window_never_prints_raw_json_diagnostics() {
        let text = "{\"reason\":\"compiler-artifact\",\"target\":{}}\n   Compiling x\nerror: boom\n{\"reason\":\"build-finished\"}\n";
        assert_eq!(window_lines(text, true), ["   Compiling x", "error: boom"]);
        // Журнал не структурного шага — вывод команды, JSON в нём её слова.
        assert_eq!(window_lines(text, false).len(), 4);
    }

    #[test]
    fn error_lines_are_recognised() {
        for line in [
            "error[E0080]: evaluation of constant value failed",
            "error[wildcard]: found 3 wildcard dependencies",
            "error: could not compile `dacc-cli`",
            "warning: unused import",
            "bug[unresolved-workspace-dependency]: failed to resolve",
            "test attacks::e1 ... FAILED",
            "---- attacks::e1 stdout ----",
            "Diff in /tree/src/lib.rs:3:",
            "Some expected error codes were not found: [\"E0080\"]",
        ] {
            assert!(is_error_line(line), "{line}");
        }
        for line in [
            "   Compiling dacc-core",
            "errors: none",
            "error[]: x",
            "test x ... ok",
        ] {
            assert!(!is_error_line(line), "{line}");
        }
    }
}
