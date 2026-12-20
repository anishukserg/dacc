//! Класс источника сторонней прямой зависимости в снимке рабочего пространства
//! (ADR-2026-082, работа w-component-direct-deps): поле `ext=` несёт записи
//! `имя:вид:источник`, где источник — `registry`, `git` или `path`. Разбор
//! записи — тот же `deps_of`, что у `deps=`; здесь только класс источника.
//!
//! Словарь класса определён здесь один раз и публичен: снимок пишет `cargo dacc emit workspace`
//! (крейт dacc-cli, по полю `source` метаданных cargo), читает скан, и оба берут это перечисление.

/// Откуда берётся сторонний пакет: реестр, git или путь вне рабочего пространства.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SourceClass {
    /// Реестр пакетов (`registry+…` или `sparse+…` в метаданных cargo).
    Registry,
    /// Репозиторий git (`git+…`).
    Git,
    /// Путь вне рабочего пространства (`source` — `null`).
    Path,
}

impl SourceClass {
    /// Имя класса в снимке.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            SourceClass::Registry => "registry",
            SourceClass::Git => "git",
            SourceClass::Path => "path",
        }
    }

    /// Класс по имени из снимка (обратное к [`SourceClass::name`]); незнакомое имя — `None`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<SourceClass> {
        [SourceClass::Registry, SourceClass::Git, SourceClass::Path]
            .into_iter()
            .find(|class| class.name() == name)
    }
}

#[cfg(test)]
#[path = "workspace_ext_tests.rs"]
mod tests;
