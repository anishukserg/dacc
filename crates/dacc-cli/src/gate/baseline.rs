//! База добавочного шага калитки (ADR-2026-082, работа w-gate-baseline): ключ
//! `step_<имя>_baseline` называет файл дерева со строками `ключ<TAB>описание`, и
//! калитка сверяет с ним строки, которые шаг печатает в stdout.
//!
//! Сверка идёт по ключу (до первого TAB); описание только для печати: тот же ключ с другим
//! описанием — не новая строка. Новый ключ — отказ шага всегда. Исчезнувший ключ (есть в базе,
//! нет в выводе) — отказ только при полном прогоне (`gate --full`, посадка): такую строку
//! удаляет тот же коммит. Ярусы commit и records в хуке и ночной прогон частичные: у них нет
//! коммита, чьё изменение базы они бы судили. Калитка базу не пишет: рост файла базы — ручка
//! ослабления (`loosening::quality`), удаление строк свободно.
//!
//! Источник строк и сверка разделены: [`stdout_lines`] делает строки из stdout шага, а
//! [`Gate::check_baseline`] принимает готовые строки, поэтому другой источник (разбор JSON,
//! обход членов рабочего пространства) встанет на место первого без перестройки сверки.
//! Шаг сначала проходит сам (код 0); базу сверяет только прошедший шаг.

use super::{fail, Fail, Gate};
use crate::config::ExtraStep;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// Ключей в строке отказа; остальные — числом.
const KEYS_NAMED: usize = 3;

/// Строк перечня в ответе калитки; остальные — числом.
const SHOWN: usize = 20;

/// Строка базы: ключ и описание.
pub(super) type Line = (String, String);

/// Источник строк — stdout шага: строки `ключ<TAB>описание`, `\r` в конце снят, пустые строки
/// пропущены. Повтор ключа в выводе свёртывается в первую строку. Ошибка называет номер строки
/// вывода.
pub(super) fn stdout_lines(stdout: &str) -> Result<Vec<Line>, String> {
    let mut seen = HashSet::new();
    let mut lines = parse(stdout, |number| format!("output line {number}"))?;
    lines.retain(|(key, _)| seen.insert(key.clone()));
    Ok(lines)
}

/// Строки `ключ<TAB>описание` текста; `place(номер)` называет место строки в ошибке.
fn parse(text: &str, place: impl Fn(usize) -> String) -> Result<Vec<Line>, String> {
    let mut lines = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.is_empty() {
            continue;
        }
        match line.split_once('\t') {
            Some((key, description)) if !key.is_empty() => {
                lines.push((key.to_owned(), description.to_owned()));
            }
            _ => {
                return Err(format!(
                    "{} is not `key<TAB>description`: {line:?}",
                    place(index + 1)
                ));
            }
        }
    }
    Ok(lines)
}

/// Первые `cap` элементов через `sep`; остальные — «… and K more».
fn head_and_count(items: &[String], cap: usize, sep: &str) -> String {
    let mut text = items[..items.len().min(cap)].join(sep);
    if items.len() > cap {
        text.push_str(&format!("{sep}… and {} more", items.len() - cap));
    }
    text
}

/// Ключи и строки печати: `ключ<TAB>описание` по строке.
fn rows(lines: &[&Line]) -> Vec<String> {
    lines
        .iter()
        .map(|(key, description)| format!("{key}\t{description}"))
        .collect()
}

impl Gate {
    /// Сверка stdout шага с его базой; вызывается после успешного шага. Ответ калитки с перечнем
    /// — на стандартный вывод, как у шага, `log` — журнал шага в его подвале.
    pub(super) fn baseline_step(
        &self,
        step: &ExtraStep,
        stdout: &str,
        log: &Path,
    ) -> Result<(), Fail> {
        let lines = stdout_lines(stdout)
            .map_err(|problem| fail(format!("extra step {}: baseline: {problem}", step.name)))?;
        self.check_baseline(step, &lines, log)
    }

    /// Сверка готовых строк с базой шага (`step.baseline`); без базы — сверять нечего.
    pub(super) fn check_baseline(
        &self,
        step: &ExtraStep,
        lines: &[Line],
        log: &Path,
    ) -> Result<(), Fail> {
        let Some(path) = &step.baseline else {
            return Ok(());
        };
        let name = &step.name;
        let base = self.read_baseline(name, path)?;
        let known: HashSet<&str> = base.iter().map(|(key, _)| key.as_str()).collect();
        let seen: HashSet<&str> = lines.iter().map(|(key, _)| key.as_str()).collect();
        let new: Vec<&Line> = lines
            .iter()
            .filter(|(key, _)| !known.contains(key.as_str()))
            .collect();
        let gone: Vec<&Line> = if self.full {
            base.iter()
                .filter(|(key, _)| !seen.contains(key.as_str()))
                .collect()
        } else {
            Vec::new()
        };
        if new.is_empty() && gone.is_empty() {
            return Ok(());
        }
        let (mut parts, mut detail) = (Vec::new(), String::new());
        for (lines, part, heading) in [
            (
                &new,
                "not in",
                "new lines, fix the cause (the baseline only shrinks):",
            ),
            (
                &gone,
                "gone from the output, still in",
                "gone lines, delete them from the baseline in this commit:",
            ),
        ] {
            if lines.is_empty() {
                continue;
            }
            let keys: Vec<String> = lines.iter().map(|(key, _)| key.clone()).collect();
            parts.push(format!(
                "{} {part} {path}: {}",
                lines.len(),
                head_and_count(&keys, KEYS_NAMED, ", ")
            ));
            detail.push_str(&format!(
                "{heading}\n{}\n",
                head_and_count(&rows(lines), SHOWN, "\n")
            ));
        }
        let line = format!("extra step {name}: baseline: {}", parts.join("; "));
        println!("{line}\n{}full output: {}", detail, log.display());
        Err(fail(line))
    }

    /// Строки базы из дерева; файла нет, строка неразборчива или ключ повторён — отказ с местом.
    fn read_baseline(&self, name: &str, path: &str) -> Result<Vec<Line>, Fail> {
        let text = match fs::read_to_string(self.tree.join(path)) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Err(fail(format!(
                    "extra step {name}: baseline file not found: {path}"
                )));
            }
            Err(error) => {
                return Err(fail(format!("extra step {name}: baseline {path}: {error}")));
            }
        };
        let refuse = |problem: String| fail(format!("extra step {name}: baseline {problem}"));
        let lines = parse(&text, |number| format!("{path}:{number}")).map_err(refuse)?;
        let mut first: HashMap<&str, usize> = HashMap::new();
        for (index, (key, _)) in lines.iter().enumerate() {
            if let Some(before) = first.insert(key, index) {
                return Err(refuse(format!(
                    "{path}: key {key:?} is repeated (entries {} and {})",
                    before + 1,
                    index + 1
                )));
            }
        }
        Ok(lines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(key: &str, description: &str) -> Line {
        (key.to_owned(), description.to_owned())
    }

    #[test]
    fn lines_split_at_the_first_tab_skip_blanks_and_fold_repeated_keys() {
        let lines = stdout_lines("a\tone\ttwo\r\n\nb\t\na\tlate\n").expect("разобрано");
        assert_eq!(lines, [line("a", "one\ttwo"), line("b", "")]);
    }

    #[test]
    fn a_line_without_a_tab_or_a_key_is_refused_with_its_place() {
        assert!(stdout_lines("a\tx\nplain\n")
            .expect_err("нет TAB")
            .starts_with("output line 2 is not"));
        assert!(stdout_lines("\tx\n")
            .expect_err("нет ключа")
            .starts_with("output line 1 is not"));
    }

    #[test]
    fn a_long_list_names_the_first_items_and_counts_the_rest() {
        let items: Vec<String> = (1..=5).map(|n| n.to_string()).collect();
        assert_eq!(head_and_count(&items, 3, ", "), "1, 2, 3, … and 2 more");
        assert_eq!(head_and_count(&items[..3], 3, ", "), "1, 2, 3");
    }
}
