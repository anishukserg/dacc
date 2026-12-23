//! Профиль тестов яруса коммита как ручка ослабления (ADR-2026-061 и 084, работа
//! w-test-tiers): ввод ключа `commit_test_profile` и смена имени профиля ослабляют (ярус
//! коммита гоняет меньше тестов) и требуют трейлер `Dacc-Loosen`; снятие ключа возвращает
//! все тесты и свободно.

use crate::loosening_base::{toml_loosens, toml_tightens, toml_with};

fn toml(profile: Option<&str>) -> String {
    toml_with("commit_test_profile", profile)
}

#[test]
fn entering_the_commit_test_profile_is_a_loosening() {
    toml_loosens(
        "prof-enter",
        &toml(None),
        &toml(Some("fast")),
        "commit_test_profile entered (none → fast)",
    );
}

#[test]
fn changing_the_commit_test_profile_is_a_loosening() {
    toml_loosens(
        "prof-change",
        &toml(Some("a")),
        &toml(Some("b")),
        "commit_test_profile changed (a → b)",
    );
}

#[test]
fn removing_the_commit_test_profile_is_free() {
    toml_tightens("prof-remove", &toml(Some("fast")), &toml(None));
}
