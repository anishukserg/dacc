//! Добавочные шаги калитки (ADR-2026-082, работа w-gate-extra-steps): команды
//! проекта из `dacc.toml` по ярусам commit, land и nightly. Они идут после
//! встроенных шагов и считаются отдельно: счёт `N of M` встроенных шагов не
//! меняется, вердикт называет добавочные рядом (`extra 1 of 1`).
//!
//! Шаг запускается в проверяемом дереве, без оболочки, с тайм-аутом (по
//! истечении убивается вся его группа процессов) и журналом
//! `extra-<имя>.log` рядом с журналами калитки. Закреплённая версия
//! инструмента сверяется до всех шагов яруса: отказ не ждёт долгого шага. Шаг с
//! базой (`step_<имя>_baseline`) после успеха отдаёт свой stdout сверке
//! (`baseline`); журнал `extra-<имя>.out` — его stdout, `extra-<имя>.log` — stderr.

use super::runner::{build_env, read_lossy, tree_command};
use super::timed::{run_timed, run_timed_split, Ended};
use super::{fail, start_fail, Fail, Gate};
use crate::config::ExtraStep;
use std::path::Path;
use std::time::Instant;

/// Предел ответа калитки по одному шагу, в байтах.
const OUTPUT_LIMIT: usize = 8 * 1024;

/// Тайм-аут сверки версии, секунды.
const VERSION_TIMEOUT: u64 = 60;

impl Gate {
    /// Добавочные шаги этого прогона: ночной прогон — ночные шаги, иначе ярус
    /// commit и, с `--full`, ярус land.
    pub(super) fn extra_selected(&self) -> Vec<ExtraStep> {
        self.config
            .extra_steps
            .iter()
            .filter(|step| step.runs(self.full, self.nightly))
            .cloned()
            .collect()
    }

    /// Закреплённые версии: вывод `--version` инструмента шага начинается с
    /// закреплённой строки, иначе отказ до запуска шагов. Инструмент cargo-подкоманды
    /// (`cargo llvm-cov …`) называет версию своей подкоманды: `cargo llvm-cov
    /// --version`.
    pub(super) fn extra_versions(&self, steps: &[ExtraStep]) -> Result<(), Fail> {
        for step in steps {
            let Some(pin) = &step.version else {
                continue;
            };
            let words = version_command(&step.command);
            let mut command = self.extra_command(&words[0]);
            command.args(&words[1..]).arg("--version");
            let log = self.target.join(format!("extra-{}-version.log", step.name));
            let ended = run_timed(&mut command, &log, Some(VERSION_TIMEOUT))?;
            let text = read_lossy(&log);
            let seen = text.lines().next().unwrap_or_default().trim();
            let matches = matches!(&ended, Ended::Exited(status) if status.success())
                && pin_matches(&text, pin);
            if !matches {
                return Err(start_fail(format!(
                    "extra step {}: tool version is not the pinned one — `{} --version` prints `{seen}`, the pin is `{pin}`",
                    step.name,
                    words.join(" ")
                )));
            }
        }
        Ok(())
    }

    /// Выполняет шаги по порядку; первый упавший — отказ калитки с именем шага.
    /// Возвращает число прошедших шагов.
    pub(super) fn extra_run(&self, steps: &[ExtraStep]) -> Result<usize, Fail> {
        for step in steps {
            self.extra_step(step)?;
        }
        Ok(steps.len())
    }

    /// Программа шага в проверяемом дереве с окружением сборки калитки: каталог
    /// сборки дерева, `RUSTUP_AUTO_INSTALL=0` и `CARGO_TERM_COLOR=never`, даже
    /// если программа не cargo — скрипт шага зовёт cargo сам.
    fn extra_command(&self, program: &str) -> std::process::Command {
        let mut command = tree_command(program, &self.tree);
        build_env(&mut command, &self.target);
        command
    }

    fn extra_step(&self, step: &ExtraStep) -> Result<(), Fail> {
        let (program, args) = step
            .command
            .split_first()
            .ok_or_else(|| start_fail(format!("extra step {} has no command", step.name)))?;
        let mut command = self.extra_command(program);
        command.args(args);
        let log = self.target.join(format!("extra-{}.log", step.name));
        let started = Instant::now();
        // Шаг с базой: stdout — строки базы, отдельно от журнала, где одни сообщения stderr;
        // калитка читает его из своего дескриптора, не из файла по имени.
        let (ended, stdout) = if step.baseline.is_some() {
            let out = self.target.join(format!("extra-{}.out", step.name));
            let (ended, stdout) = run_timed_split(&mut command, &log, &out, step.timeout)?;
            (ended, Some(stdout))
        } else {
            (run_timed(&mut command, &log, step.timeout)?, None)
        };
        let (line, passed) = match ended {
            Ended::Exited(status)
                if status.success()
                    || status.code().is_some_and(|code| step.reports_code(code)) =>
            {
                (
                    format!(
                        "extra step {}: ok in {:.1} s",
                        step.name,
                        started.elapsed().as_secs_f64()
                    ),
                    true,
                )
            }
            Ended::Exited(status) => {
                let code = status
                    .code()
                    .map_or_else(|| "signal".to_owned(), |code| code.to_string());
                (
                    format!("extra step {}: failed (code {code})", step.name),
                    false,
                )
            }
            Ended::TimedOut => (
                format!(
                    "extra step {}: timed out after {} s",
                    step.name,
                    step.timeout.unwrap_or_default()
                ),
                false,
            ),
        };
        let mut text = read_lossy(&log);
        if let (Some(stdout), false) = (&stdout, passed) {
            text.push_str(stdout);
        }
        if !passed {
            println!("{}", render(&line, &text, &log));
            return Err(fail(line));
        }
        // Строка `ok` — после сверки: отказ базы открывает ответ по шагу.
        // `text` у прошедшего шага — журнал: при базе в нём один stderr.
        let refusal = stdout.and_then(|stdout| self.baseline_step(step, &stdout, &text).err());
        if let Some(refusal) = refusal {
            println!("{}", render(&refusal.line, &refusal.detail, &log));
            return Err(fail(refusal.line));
        }
        println!("{}", render(&line, &text, &log));
        Ok(())
    }
}

/// Вывод `--version` начинается с закреплённой строки, и версия в нём кончается
/// там же: после строки конец текста или символ, не буква и не цифра. Голый
/// префикс принял бы `0.2.10` под закреплённое `0.2.1`.
fn pin_matches(text: &str, pin: &str) -> bool {
    text.trim_start()
        .strip_prefix(pin)
        .is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric()))
}

/// Программа, чьё `--version` сверяется: у `cargo [+тулчейн] <подкоманда> …` —
/// подкоманда (`cargo-llvm-cov` отвечает на `cargo llvm-cov --version`), у
/// остальных — сама программа.
fn version_command(command: &[String]) -> Vec<String> {
    let mut words = vec![command[0].clone()];
    if command[0] == "cargo" {
        for word in &command[1..] {
            words.push(word.clone());
            if !word.starts_with(['+', '-']) {
                break;
            }
        }
    }
    words
}

/// Ответ калитки по шагу: первая строка — вердикт шага, дальше вывод шага и
/// путь его журнала; всё не больше `OUTPUT_LIMIT`. Длинный вывод теряет
/// середину: первая строка вывода и хвост остаются (итог команды стоит в
/// конце), на месте разреза — пометка `… shown X of Y bytes …`.
fn render(line: &str, text: &str, log: &Path) -> String {
    let footer = format!("full output: {}", log.display());
    // Запас на пометку обрезки и переводы строк.
    let room = OUTPUT_LIMIT.saturating_sub(line.len() + footer.len() + 80);
    let text = text.trim_end();
    if text.len() <= room {
        return if text.is_empty() {
            format!("{line}\n{footer}")
        } else {
            format!("{line}\n{text}\n{footer}")
        };
    }
    // Голова — первая строка вывода, не длиннее четверти места.
    let first = text.find('\n').unwrap_or(text.len());
    let head = &text[..floor_boundary(text, first.min(room / 4))];
    let mut start = text.len() - (room - head.len());
    while !text.is_char_boundary(start) {
        start += 1;
    }
    // Хвост — с начала строки, если она есть в остатке: рваная строка не
    // читается.
    if let Some(newline) = text[start..].find('\n') {
        start += newline + 1;
    }
    let tail = &text[start..];
    format!(
        "{line}\n{head}\n… shown {} of {} bytes …\n{tail}\n{footer}",
        head.len() + tail.len(),
        text.len()
    )
}

/// Ближайшая слева граница символа не дальше `at`.
fn floor_boundary(text: &str, mut at: usize) -> usize {
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn words(text: &str) -> Vec<String> {
        text.split(' ').map(str::to_owned).collect()
    }

    #[test]
    fn a_cargo_subcommand_names_its_own_version() {
        assert_eq!(
            version_command(&words("cargo llvm-cov nextest")),
            ["cargo", "llvm-cov"]
        );
        assert_eq!(
            version_command(&words("cargo +nightly mutants --test-tool nextest")),
            ["cargo", "+nightly", "mutants"]
        );
        assert_eq!(version_command(&words("sh check.sh")), ["sh"]);
        assert_eq!(version_command(&words("cargo")), ["cargo"]);
    }

    #[test]
    fn the_answer_is_one_verdict_line_then_the_output() {
        let log = PathBuf::from("/t/extra-s.log");
        assert_eq!(
            render("extra step s: ok in 0.1 s", "a\nb\n", &log),
            "extra step s: ok in 0.1 s\na\nb\nfull output: /t/extra-s.log"
        );
        assert_eq!(
            render("extra step s: ok in 0.1 s", "", &log),
            "extra step s: ok in 0.1 s\nfull output: /t/extra-s.log"
        );
    }

    #[test]
    fn a_long_output_keeps_its_first_line_and_tail_and_cuts_the_middle() {
        let log = PathBuf::from("/t/extra-s.log");
        let mut text = String::new();
        for n in 0..3000 {
            text.extend(["line ", &n.to_string(), " ёё\n"]);
        }
        let answer = render("extra step s: failed (code 1)", &text, &log);
        assert!(answer.len() <= OUTPUT_LIMIT, "{} bytes", answer.len());
        let mut lines = answer.lines();
        assert_eq!(lines.next(), Some("extra step s: failed (code 1)"));
        // Первая строка вывода на месте, за ней пометка, затем хвост.
        assert_eq!(lines.next(), Some("line 0 ёё"));
        let note = lines.next().expect("пометка");
        assert!(
            note.starts_with("… shown ")
                && note.contains(&format!(" of {} bytes …", text.trim_end().len())),
            "{note}"
        );
        assert!(answer.contains("line 2999 ёё"));
        assert!(!answer.contains("line 1500 ёё"));
        assert!(answer.ends_with("full output: /t/extra-s.log"));
    }

    #[test]
    fn a_very_long_first_line_is_cut_to_a_quarter_of_the_room() {
        let log = PathBuf::from("/t/extra-s.log");
        let text = format!("{}\n{}", "ё".repeat(20_000), "tail line\n".repeat(2000));
        let answer = render("v", &text, &log);
        assert!(answer.len() <= OUTPUT_LIMIT, "{} bytes", answer.len());
        assert!(answer.contains("… shown "));
        assert!(answer.contains("tail line\nfull output: "));
    }

    #[test]
    fn a_version_pin_ends_at_a_word_boundary() {
        // Закреплённое `0.2.1` не принимает `0.2.10`.
        assert!(!pin_matches("cargo-dupes 0.2.10\n", "cargo-dupes 0.2.1"));
        assert!(pin_matches("cargo-dupes 0.2.1\n", "cargo-dupes 0.2.1"));
        assert!(pin_matches("cargo-dupes 0.2.1", "cargo-dupes 0.2.1"));
        assert!(pin_matches("cargo-dupes 0.2.1 (abc)", "cargo-dupes 0.2.1"));
        assert!(pin_matches("rustqual 1.8.3\n", "rustqual 1.8"));
        assert!(!pin_matches("rustqual 1.80\n", "rustqual 1.8"));
        assert!(pin_matches("rustqual 1.8-rc1\n", "rustqual 1.8"));
        assert!(pin_matches("rustqual 1.8+build\n", "rustqual 1.8"));
        assert!(pin_matches("\n rustqual 1.8 \n", "rustqual 1.8"));
        assert!(!pin_matches("other 1.8\n", "rustqual 1.8"));
    }
}
