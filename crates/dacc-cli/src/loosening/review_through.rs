//! Граница привязки ревью — `review_binding_through` в `dacc.toml` (ADR-2026-080,
//! работа w-review-binding-through). Приземления, внесённые в журнал до неё,
//! пересмотр не судит по привязке ревью к дереву. Граница сама — не лазейка:
//! введение и перенос не к предку прежней — ручка ослабления, как у границы
//! одобренных выдач (`cutoff`), и действует граница, только приземлённая
//! держателем loosen (`gate::journal_through`). Слияние судится против автоматического слияния
//! родителей ([`super::reference`], работа w-merge-loosening): слияние, разрешённое в сторону,
//! ответвлённую до переноса границы назад, возвращает прежнее значение, и это перенос вперёд.

use super::cutoff;
use super::reference::{self, Scope};
use crate::config::Config;
use crate::layout;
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

/// Ручка, которую коммит `commit` вносит в границу против опорного состояния (родитель обычного
/// коммита, автоматическое слияние родителей у слияния, [`super::reference`]); пусто — граница не
/// ослаблена. Стороны читаются правилом `cutoff::sides`, общим с границей одобренных выдач
/// (`grants::introduced`): новая сторона, которую не разобрать, ручки не даёт (ключ из неё не в
/// силе, а следующий читаемый коммит судится против неё), а старая читается как «ключа нет», и
/// ручка есть, только если новая сторона несёт ключ. Коммит, сломавший разбор и внесший ключ,
/// исправляет следующий, и тот судится. `Err` — разность коммита нечем прочитать.
pub(crate) fn commit_knobs(dir: &Path, commit: &str) -> Result<Vec<String>, String> {
    let reference = reference::of_commit(dir, commit, &Scope::Settings)?;
    let mut out: Vec<String> = Vec::new();
    for compared in reference.compared(dir, commit)? {
        if !compared.changed.iter().any(|path| path == layout::CONFIG) {
            continue;
        }
        if let Some((old, new)) = cutoff::sides(dir, &compared.before, commit) {
            for knob in knobs(dir, &old, &new) {
                if !out.contains(&knob) {
                    out.push(knob);
                }
            }
        }
    }
    Ok(out)
}
