//! Профиль исполнителя задаётся один раз (работа w-executor-config,
//! ADR-2026-063): переменная окружения `DACC_EXECUTOR` перекрывает настройку
//! git `dacc.executor`; нет ни той, ни другой — профиль не объявлен.
//!
//! Одна функция на оба пути допуска (приземление и выдача работы): порядок
//! источников не может разойтись между ними.

use crate::git;
use std::path::Path;

/// Переменная окружения с профилем.
pub(crate) const ENV: &str = "DACC_EXECUTOR";
/// Ключ настройки git с профилем.
pub(crate) const GIT_KEY: &str = "dacc.executor";

/// Объявленный профиль: окружение, затем `git config --get dacc.executor` в
/// репозитории, которому принадлежит каталог `doc`. Пустое значение — не
/// объявление. `None` — профиль не объявлен нигде.
pub(crate) fn profile(doc: &Path) -> Option<String> {
    let from_env = std::env::var_os(ENV).map(|value| value.to_string_lossy().trim().to_owned());
    resolve(from_env, || from_git(doc))
}

/// Порядок источников: непустое окружение побеждает настройку git.
fn resolve(env: Option<String>, git_value: impl FnOnce() -> Option<String>) -> Option<String> {
    env.filter(|value| !value.is_empty())
        .or_else(|| git_value().filter(|value| !value.is_empty()))
}

/// Настройка git из ближайшего существующего каталога `doc` или его предков:
/// каталога документов может не быть в новом проекте.
fn from_git(doc: &Path) -> Option<String> {
    let dir = doc.ancestors().find(|dir| dir.is_dir())?;
    git::read(dir, &["config", "--get", GIT_KEY]).map(|value| value.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::resolve;

    #[test]
    fn the_environment_wins_over_git() {
        let git = || Some("from-git".to_owned());
        assert_eq!(
            resolve(Some("from-env".to_owned()), git).as_deref(),
            Some("from-env")
        );
        assert_eq!(resolve(None, git).as_deref(), Some("from-git"));
        assert_eq!(
            resolve(Some(String::new()), git).as_deref(),
            Some("from-git")
        );
        assert_eq!(resolve(None, || None), None);
        assert_eq!(resolve(None, || Some(String::new())), None);
    }
}
