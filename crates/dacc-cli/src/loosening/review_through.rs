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
const KEY: &str = "review_binding_through";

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
/// граница не ослаблена. Настройка, которую нынешний разбор не принимает, ключа не
/// задаёт, как у выдач прав (`grant_knobs`): новая сторона, которую не разобрать, ручки
/// не даёт (ключ из неё не в силе, а следующий читаемый коммит судится против неё), а
/// старая читается как «ключа нет», и ручка есть, только если новая сторона несёт ключ.
/// Коммит, сломавший разбор и внесший ключ, исправляет следующий, и тот судится.
pub(crate) fn commit_knobs(dir: &Path, commit: &str) -> Vec<String> {
    let Ok(new) = Config::read_tree(dir, commit) else {
        return Vec::new();
    };
    let old = Config::read_tree(dir, &format!("{commit}^")).unwrap_or_default();
    knobs(dir, &old, &new)
}
