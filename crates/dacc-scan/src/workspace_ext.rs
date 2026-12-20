//! Класс источника сторонней прямой зависимости в снимке рабочего пространства
//! (ADR-2026-082, работа w-component-direct-deps): поле `ext=` несёт записи
//! `имя:вид:источник`, где источник — `registry`, `git` или `path`. Разбор
//! записи — тот же `deps_of`, что у `deps=`; здесь только класс источника.

/// Откуда берётся сторонний пакет: реестр, git или путь вне рабочего пространства.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SourceClass {
    Registry,
    Git,
    Path,
}

impl SourceClass {
    /// Класс по записи снимка; незнакомый — `None`.
    pub(crate) fn of(name: &str) -> Option<SourceClass> {
        match name {
            "registry" => Some(SourceClass::Registry),
            "git" => Some(SourceClass::Git),
            "path" => Some(SourceClass::Path),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "workspace_ext_tests.rs"]
mod tests;
