//! Прямые зависимости пакета из `cargo metadata` (ADR-2026-082, работа
//! w-component-direct-deps): единый обход `packages[].dependencies`. Его
//! читают снимок рабочего пространства ([`crate::workspace`]: зависимости от
//! членов и сторонние прямые) и ярус записей калитки (замыкание зависимых
//! реестра, [`crate::gate`]), и третьего прохода по этому массиву нет.
//!
//! Вид зависимости и класс её источника читаются из полей метаданных. Чего
//! метаданные не дали прочесть — отказ с причиной, а не молчаливая подмена.

use crate::json_read::Value;

/// Вид зависимости в манифесте. Порядок вариантов — порядок записей снимка.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    /// `[dependencies]`.
    Normal,
    /// `[build-dependencies]`.
    Build,
    /// `[dev-dependencies]`.
    Dev,
}

impl Kind {
    /// Имя вида в снимке.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Kind::Normal => "normal",
            Kind::Build => "build",
            Kind::Dev => "dev",
        }
    }

    /// Вид зависимости из метаданных: поле `kind` — `null` у обычной, иначе
    /// `"build"` или `"dev"`. Незнакомый вид — отказ, а не молчаливая подмена.
    pub(crate) fn of(dependency: &Value) -> Result<Kind, String> {
        let kind = dependency
            .get("kind")
            .ok_or_else(|| "cargo metadata: a dependency has no `kind`".to_owned())?;
        if kind.is_null() {
            return Ok(Kind::Normal);
        }
        match kind.as_str() {
            Some("build") => Ok(Kind::Build),
            Some("dev") => Ok(Kind::Dev),
            _ => Err("cargo metadata: unknown dependency `kind`".to_owned()),
        }
    }
}

/// Откуда берётся зависимость: класс поля `source` метаданных.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum SourceClass {
    /// Реестр пакетов: `registry+…` или `sparse+…`.
    Registry,
    /// Репозиторий git: `git+…`.
    Git,
    /// Путь: `source` — `null`.
    Path,
}

impl SourceClass {
    /// Имя класса в снимке.
    pub(crate) fn name(self) -> &'static str {
        match self {
            SourceClass::Registry => "registry",
            SourceClass::Git => "git",
            SourceClass::Path => "path",
        }
    }

    /// Класс источника зависимости из метаданных; незнакомый — отказ.
    fn of(dependency: &Value) -> Result<SourceClass, String> {
        let source = dependency
            .get("source")
            .ok_or_else(|| "cargo metadata: a dependency has no `source`".to_owned())?;
        if source.is_null() {
            return Ok(SourceClass::Path);
        }
        let text = source.as_str().unwrap_or_default();
        if text.starts_with("registry+") || text.starts_with("sparse+") {
            Ok(SourceClass::Registry)
        } else if text.starts_with("git+") {
            Ok(SourceClass::Git)
        } else {
            Err("cargo metadata: unknown dependency `source`".to_owned())
        }
    }
}

/// Прямая зависимость пакета: имя пакета (не переименование), вид и источник.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Dependency<'a> {
    pub(crate) name: &'a str,
    pub(crate) kind: Kind,
    pub(crate) source: SourceClass,
}

/// Прямые зависимости пакета любого вида, в порядке метаданных. Пакет без массива
/// `dependencies` или зависимость без имени, вида или источника — отказ.
pub(crate) fn dependencies(package: &Value) -> Result<Vec<Dependency<'_>>, String> {
    package
        .get("dependencies")
        .and_then(Value::as_array)
        .ok_or_else(|| "cargo metadata: a package has no array `dependencies`".to_owned())?
        .iter()
        .map(|dependency| {
            Ok(Dependency {
                name: dependency
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "cargo metadata: a dependency has no `name`".to_owned())?,
                kind: Kind::of(dependency)?,
                source: SourceClass::of(dependency)?,
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "workspace_deps_tests.rs"]
mod tests;
