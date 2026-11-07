//! Граница привязки ревью — `review_binding_through` в `dacc.toml` (ADR-2026-080,
//! работа w-review-binding-through). Приземления, внесённые в журнал до неё,
//! пересмотр не судит по привязке ревью к дереву. Граница сама — не лазейка:
//! введение и перенос не к предку прежней — ручка ослабления, как у границы
//! одобренных выдач (`cutoff`), и действует граница, только приземлённая
//! держателем loosen (`gate::journal_through`).

use super::cutoff;
use crate::config::Config;
use std::path::Path;

/// Ключ границы в `dacc.toml`; ручка названа им.
pub(crate) const KEY: &str = "review_binding_through";

/// Ручка переноса границы между двумя настройками.
pub(super) fn knobs(dir: &Path, old: &Config, new: &Config) -> Vec<String> {
    cutoff::moved(
        dir,
        KEY,
        old.review_binding_through.as_deref(),
        new.review_binding_through.as_deref(),
    )
}

/// Ручка, которую коммит `commit` вносит в границу против первого родителя; пусто —
/// граница не ослаблена. Настройка, которую не разобрать с любой стороны, — ручка:
/// ключ мог войти вместе с ней.
pub(crate) fn commit_knobs(dir: &Path, commit: &str) -> Vec<String> {
    let parent = format!("{commit}^");
    match (
        Config::read_tree(dir, &parent),
        Config::read_tree(dir, commit),
    ) {
        (Ok(old), Ok(new)) => knobs(dir, &old, &new),
        _ => vec![format!("{KEY} moved (the settings are not read)")],
    }
}
