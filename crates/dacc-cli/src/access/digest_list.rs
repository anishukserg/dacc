//! Отказ nextest составить список тестов (решение 74, работа w-gate-nextest).
//!
//! nextest опрашивает каждый тестовый бинарь через `--list --format terse`, и
//! один бинарь, не ответивший протоколом libtest, роняет весь прогон: заголовок
//! `error: creating test list failed` один на все бинарники, а виновного называет
//! строка после `Caused by:`. Цель с `harness = false` и своим `main` отвечает
//! так либо печатью, не оканчивающейся на `: test`, либо кодом выхода:
//!
//! ```text
//! error: creating test list failed
//!
//! Caused by:
//!   for `p::bin`, line "bin ran" did not end with the string ": test" or ": benchmark"
//!   full output:
//!   bin ran
//! ```
//!
//! ```text
//! Caused by:
//!   for `p::bin`, command `/target/debug/deps/bin-3c35 --list --format terse` exited with exit code 3
//!   --- stdout:
//!
//!   --- stderr:
//!   bin broke
//! ```
//!
//! Без причины digest оставлял бы заголовок, а строки под ним уходили бы в
//! подавленные: читатель не узнал бы, какой бинарь сломал список. Причина
//! склеивается с заголовком одной строкой; длинный путь команды сокращается до
//! имени файла, чтобы код выхода не потерялся в усечённом хвосте.

use super::digest_text::{clean_line, strip_time};

/// Заголовок ошибки списка тестов.
const HEAD: &str = "creating test list failed";

/// Сколько строк после `Caused by:` просматривается в поисках stderr процесса.
const SCAN: usize = 12;

/// Заголовок вместе с причиной, если это отказ списка и под ним названа причина;
/// `rest` — строки журнала после заголовка.
pub(super) fn with_cause(head: &str, rest: &[&str]) -> Option<String> {
    if head != HEAD {
        return None;
    }
    let mut lines = rest
        .iter()
        .map(|line| strip_time(&clean_line(line)).trim().to_owned())
        .filter(|line| !line.is_empty());
    if lines.next().as_deref() != Some("Caused by:") {
        return None;
    }
    let reason = lines.next().filter(|line| line.starts_with("for `"))?;
    let tail: Vec<String> = lines.take(SCAN).collect();
    let stderr = tail
        .iter()
        .position(|line| line == "--- stderr:")
        .and_then(|at| tail.get(at + 1))
        .filter(|line| line.as_str() != "---");
    let mut text = format!("{HEAD}: {}", short_command(&reason));
    if let Some(line) = stderr {
        text.push_str(&format!(" (stderr: {line})"));
    }
    Some(text)
}

/// Причина с командой, сокращённой до имени файла бинаря: путь в
/// `command `/…/bin-3c35 --list …`` длиннее остального и вытесняет код выхода.
fn short_command(reason: &str) -> String {
    let Some((before, rest)) = reason.split_once("command `") else {
        return reason.to_owned();
    };
    let Some((command, after)) = rest.split_once('`') else {
        return reason.to_owned();
    };
    let (program, args) = command.split_once(' ').unwrap_or((command, ""));
    let name = program.rsplit('/').next().unwrap_or(program);
    let joined = if args.is_empty() {
        name.to_owned()
    } else {
        format!("{name} {args}")
    };
    format!("{before}command `{joined}`{after}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_print_that_is_not_the_libtest_protocol_names_the_binary() {
        let rest = [
            "",
            "Caused by:",
            "  for `p::bin`, line \"bin ran\" did not end with the string \": test\" or \": benchmark\"",
            "  full output:",
            "  bin ran",
        ];
        assert_eq!(
            with_cause(HEAD, &rest).as_deref(),
            Some("creating test list failed: for `p::bin`, line \"bin ran\" did not end with the string \": test\" or \": benchmark\"")
        );
    }

    #[test]
    fn an_exit_code_keeps_the_binary_the_code_and_the_first_stderr_line() {
        let rest = [
            "",
            "Caused by:",
            "  for `p::bin`, command `/t/debug/deps/bin-3c35 --list --format terse` exited with exit code 3",
            "  --- stdout:",
            "",
            "  --- stderr:",
            "  bin broke",
            "",
            "  ---",
        ];
        assert_eq!(
            with_cause(HEAD, &rest).as_deref(),
            Some("creating test list failed: for `p::bin`, command `bin-3c35 --list --format terse` exited with exit code 3 (stderr: bin broke)")
        );
    }

    #[test]
    fn only_the_list_header_with_a_named_binary_is_extended() {
        let rest = ["", "Caused by:", "  for `p::bin`, line \"x\" did not end"];
        assert_eq!(with_cause("test run failed", &rest), None);
        // Без «Caused by:» или без «for `…`» причины нет.
        assert_eq!(with_cause(HEAD, &["", "  for `p::bin`, x"]), None);
        assert_eq!(
            with_cause(HEAD, &["", "Caused by:", "  disk is full"]),
            None
        );
        assert_eq!(with_cause(HEAD, &[]), None);
        // Пустая строка stderr: сразу конец блока.
        let empty = [
            "Caused by:",
            "  for `p::bin`, command `bin --list` exited with exit code 4",
            "  --- stderr:",
            "  ---",
        ];
        assert_eq!(
            with_cause(HEAD, &empty).as_deref(),
            Some("creating test list failed: for `p::bin`, command `bin --list` exited with exit code 4")
        );
    }
}
