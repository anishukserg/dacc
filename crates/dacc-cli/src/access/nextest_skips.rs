//! Что прогон nextest не запустил (ADR-2026-084, работа w-test-tiers): ярус коммита с
//! `commit_test_profile` называет это в вердикте. Источник один — журнал шага, и локальный
//! прогон, и прогон на тестовой машине дают его одинаково.
//!
//! Две доли, и обе нужны. Тесты, отфильтрованные внутри запущенного бинаря, считает строка
//! Summary (`N skipped`). Бинарь, который отфильтрован целиком `default-filter` профиля,
//! в Summary не попадает вовсе — его тесты nextest не считает, и журнал называет только
//! число бинарей в строке `Starting` (`1 binary skipped via profile.fast.default-filter`,
//! проверено на настоящем прогоне 2026-12-16). Точное число тестов в пропущенных бинарях
//! журналу неизвестно, и вердикт его не выдумывает.

use super::digest_parse;
use super::digest_text::clean_line;
use std::fs;
use std::path::Path;

/// Не запущенное прогоном: тесты из Summary и бинари профиля из строки `Starting`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NextestSkips {
    /// Тесты запущенных бинарей, которые прогон пропустил или отфильтровал.
    pub(crate) tests: usize,
    /// Бинари, которые профиль исключил целиком (`default-filter`).
    pub(crate) binaries: usize,
}

/// Не запущенное прогоном журнала; `None` — итога nextest в журнале нет.
pub(crate) fn nextest_skips(log: &Path) -> Option<NextestSkips> {
    let text = String::from_utf8_lossy(&fs::read(log).ok()?).into_owned();
    let digest = digest_parse::parse(&text);
    (digest.summaries > 0).then(|| NextestSkips {
        tests: digest.skipped,
        binaries: text.lines().map(profile_binaries).sum(),
    })
}

/// Число бинарей, исключённых профилем, в строке `Starting …`: слова `N binary|binaries`
/// (`skipped`) `via profile.<имя>.default-filter`. Прочая строка — нуль.
/// Цвет ANSI (`CARGO_TERM_COLOR=always` вне калитки: свои шаги она гоняет с `never`) срезается до разбора: в цветной
/// строке перед каждым словом стоит `ESC[…m`, и без среза `Starting` не опознаётся.
fn profile_binaries(line: &str) -> usize {
    let line = clean_line(line);
    let line = line.trim();
    if !line.starts_with("Starting ") {
        return 0;
    }
    let words: Vec<&str> = line
        .split(|c: char| c.is_whitespace() || c == '(' || c == ')' || c == ',')
        .filter(|word| !word.is_empty())
        .collect();
    let mut total = 0;
    for (at, word) in words.iter().enumerate() {
        if !matches!(*word, "binary" | "binaries") || at == 0 {
            continue;
        }
        let mut next = at + 1;
        if words.get(next) == Some(&"skipped") {
            next += 1;
        }
        let via = words.get(next) == Some(&"via")
            && words
                .get(next + 1)
                .is_some_and(|w| w.starts_with("profile."));
        if via {
            total += words[at - 1].parse::<usize>().unwrap_or(0);
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_binaries_of_the_profile_are_read_from_every_real_shape_of_the_starting_line() {
        for (line, binaries) in [
            // Строки настоящего nextest 0.9.137 на пробном крейте, профиль с `default-filter`
            // по бинарю и по имени теста (2026-12-16): без цвета и при `CARGO_TERM_COLOR=always`.
            ("    Starting 1 test across 2 binaries (1 test and 1 binary skipped via profile.fast.default-filter)", 1),
            (
                "\u{1b}[32;1m    Starting\u{1b}[0m \u{1b}[1m1\u{1b}[0m test across \u{1b}[1m2\u{1b}[0m binaries (\u{1b}[1m1\u{1b}[0m test and \u{1b}[1m1\u{1b}[0m binary \u{1b}[33;1mskipped\u{1b}[0m via \u{1b}[1mprofile.fast.default-filter\u{1b}[0m)",
                1,
            ),
            ("Starting 3 tests across 7 binaries (1 binary skipped via profile.fast.default-filter)", 1),
            ("    Starting 9 tests across 7 binaries (20 binaries skipped via profile.fast.default-filter)", 20),
            ("Starting 0 tests across 294 binaries (2852 tests and 20 binaries skipped, including 20 binaries via profile.fast.default-filter)", 20),
            ("Starting 45 tests across 3 binaries (311 binaries skipped)", 0),
            ("Starting 5 tests across 3 binaries", 0),
            ("Summary [ 0.1s] 3 tests run: 3 passed, 1 skipped", 0),
        ] {
            assert_eq!(profile_binaries(line), binaries, "{line}");
        }
    }
}
