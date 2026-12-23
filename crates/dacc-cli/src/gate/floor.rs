//! Сверка числа с полом — одна функция для атак и для тестов (работа w-gate-tests-floor): что
//! считаем, число, пол и ключ настройки, который называет отказ. Второй сверки в калитке нет.
//!
//! Пол атак — точный, когда задан явно (`==`, ключ называет отказ «выше пола»), и нижняя граница
//! без явного значения; пол тестов — нижняя граница всегда (`>=`): точный пол заставил бы править
//! `dacc.toml` почти каждым коммитом с тестом, и текст отказа о нём поднимал бы пол сам
//! (`regen`, `hint`) — у пола тестов такого текста нет.

use crate::layout;

/// Число `count` того, что считаем (`what`: `attacks`, `tests`), против пола `floor`. С `exact_key`
/// пол точный: число выше него — отказ, который называет ключ. `on` — приставка текста отказа для
/// другого тулчейна (`on 1.83.0 `) или пустая строка. Ошибка — текст отказа без подписи шага.
pub(super) fn check_count(
    what: &str,
    count: usize,
    floor: usize,
    exact_key: Option<&str>,
    on: &str,
) -> Result<(), String> {
    if count < floor {
        return Err(format!(
            "{on}{what} passed {count} at floor {floor} — {what} were not run or were removed"
        ));
    }
    match exact_key {
        Some(key) if count > floor => Err(format!(
            "{on}{what} passed {count} above the exact floor {floor} — update the floor: set {key} = \"{count}\" in {}",
            layout::CONFIG
        )),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lower_bound_refuses_only_below_and_names_the_count_and_the_floor() {
        assert_eq!(check_count("tests", 5, 5, None, ""), Ok(()));
        assert_eq!(check_count("tests", 900, 5, None, ""), Ok(()));
        assert_eq!(
            check_count("tests", 0, 5, None, "").expect_err("ниже пола"),
            "tests passed 0 at floor 5 — tests were not run or were removed"
        );
    }
}
