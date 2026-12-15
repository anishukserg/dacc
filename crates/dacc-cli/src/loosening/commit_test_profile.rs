//! Профиль тестов яруса коммита — `commit_test_profile` в `dacc.toml` (ADR-2026-084, работа
//! w-test-tiers). Ключ сужает тесты калитки коммита до профиля nextest: без ключа идут все
//! тесты, с ключом — только профиль. Ввод ключа и смена имени профиля — ослабление: ярус
//! коммита проверяет меньше. Снятие ключа возвращает все тесты и ужесточает.

use crate::config::Config;

/// Ключ профиля в `dacc.toml`; ручки названы им.
const KEY: &str = "commit_test_profile";

/// Ручка ключа между двумя настройками; пусто — проверка не ослаблена (ключ снят или не менялся).
pub(super) fn knobs(old: &Config, new: &Config) -> Vec<String> {
    let Some(now) = &new.commit_test_profile else {
        return Vec::new();
    };
    match &old.commit_test_profile {
        None => vec![format!("{KEY} entered (none → {now})")],
        Some(was) if was != now => vec![format!("{KEY} changed ({was} → {now})")],
        Some(_) => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(profile: Option<&str>) -> Config {
        Config {
            commit_test_profile: profile.map(str::to_owned),
            ..Config::default()
        }
    }

    #[test]
    fn entering_the_key_and_changing_the_profile_are_knobs() {
        assert_eq!(
            knobs(&with(None), &with(Some("fast"))),
            ["commit_test_profile entered (none → fast)"]
        );
        assert_eq!(
            knobs(&with(Some("a")), &with(Some("b"))),
            ["commit_test_profile changed (a → b)"]
        );
    }

    #[test]
    fn removing_or_keeping_the_key_is_free() {
        assert!(knobs(&with(Some("fast")), &with(None)).is_empty());
        assert!(knobs(&with(Some("fast")), &with(Some("fast"))).is_empty());
        assert!(knobs(&with(None), &with(None)).is_empty());
    }
}
