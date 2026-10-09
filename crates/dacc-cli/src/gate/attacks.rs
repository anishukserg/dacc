//! Счёт прошедших атак и пол их числа.
//!
//! Пол без явной настройки — нижняя граница (`>=`): у потребителя число атак
//! своё, и зашитое число DACC отказывало бы в чужом дереве всегда (решение 20).
//! Пол, заданный в `dacc.toml` явно, — точное число (`==`): запас между полом и
//! числом прошедших атак молча терял бы удалённые атаки, поэтому и прирост числа
//! требует обновить запись.

use super::{fail, read_lossy, Fail};
use crate::config::Config;
use crate::layout;
use std::path::Path;

/// Пол числа атак. `on` — приставка текста отказа для другого тулчейна
/// (`on 1.83.0 `) или пустая строка.
pub(super) fn check_floor(config: &Config, attacks: usize, on: &str) -> Result<(), Fail> {
    let floor = config.doctest_floor;
    if attacks < floor {
        return Err(fail(format!(
            "{on}attacks passed {attacks} at floor {floor} — attacks were not run or were removed"
        )));
    }
    if config.doctest_floor_exact && attacks > floor {
        return Err(fail(format!(
            "{on}attacks passed {attacks} above the exact floor {floor} — update the floor: set doctest_floor = \"{attacks}\" in {}",
            layout::CONFIG
        )));
    }
    Ok(())
}

/// Число прошедших атакующих doctest в журнале cargo test: только doctest,
/// объявленные падающими при компиляции (работа 46). Обычные примеры пола не
/// набирают — иначе обещание «атаки не удалены» держалось бы доброй волей.
pub(super) fn count_attacks(log: &Path) -> usize {
    read_lossy(log)
        .lines()
        .filter(|line| is_passed_attack(line))
        .count()
}

/// `test <файл> - <элемент> (line N) - compile fail ... ok`.
fn is_passed_attack(line: &str) -> bool {
    let Some(rest) = line
        .strip_prefix("test ")
        .and_then(|rest| rest.strip_suffix(" ... ok"))
    else {
        return false;
    };
    let Some(rest) = rest.strip_suffix(" - compile fail") else {
        return false;
    };
    let Some(open) = rest.rfind("(line ") else {
        return false;
    };
    let Some(number) = rest[open + "(line ".len()..].strip_suffix(')') else {
        return false;
    };
    let head = &rest[..open];
    !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit())
        && head
            .split_once(" - ")
            .is_some_and(|(file, item)| !file.is_empty() && !item.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_attacks_are_counted_toward_the_floor() {
        // Обычный doctest чтения реестра пола атак не набирает (работа 46).
        assert!(!is_passed_attack(
            "test crates/dacc-core/src/nonempty.rs - nonempty::NonEmpty (line 12) ... ok"
        ));
        // Атакующий doctest — набирает.
        assert!(is_passed_attack(
            "test crates/dacc-knowledge/src/attacks.rs - attacks (line 11) - compile fail ... ok"
        ));
        for line in [
            "test attacks::e1 ... ok",
            "test crates/a.rs - x (line 3) ... FAILED",
            "test crates/a.rs - x (line three) - compile fail ... ok",
            "test result: ok. 20 passed; 0 failed",
        ] {
            assert!(!is_passed_attack(line), "{line}");
        }
    }

    fn config(floor: usize, exact: bool) -> Config {
        Config {
            doctest_floor: floor,
            doctest_floor_exact: exact,
            ..Config::default()
        }
    }

    #[test]
    fn an_exact_floor_is_an_equality() {
        assert!(check_floor(&config(3, true), 3, "").is_ok());
        let below = check_floor(&config(3, true), 2, "").expect_err("меньше пола");
        assert_eq!(
            below.step,
            "attacks passed 2 at floor 3 — attacks were not run or were removed"
        );
        let above = check_floor(&config(3, true), 4, "on 1.83.0 ").expect_err("больше пола");
        assert_eq!(
            above.step,
            "on 1.83.0 attacks passed 4 above the exact floor 3 — update the floor: set doctest_floor = \"4\" in dacc.toml"
        );
    }

    #[test]
    fn an_unset_floor_is_a_lower_bound() {
        assert!(check_floor(&config(20, false), 37, "").is_ok());
        assert!(check_floor(&config(20, false), 19, "").is_err());
    }
}
