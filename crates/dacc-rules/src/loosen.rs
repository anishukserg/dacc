//! Что в изменении меры ослабляет правило (ADR-2026-061, решение 68).
//!
//! Храповик правил ослабляется параметром меры, и ручку называет сама мера: знание о том, какое
//! направление изменения параметра мягче, живёт рядом с параметром, а не в калитке. Калитка
//! печатает названные ручки и требует трейлер `Dacc-Loosen`. Ужесточение — пустой ответ.
//!
//! Общие правила параметров, одинаковые для каждой меры:
//!
//! - число: больше — мягче;
//! - флаг ограничения области (`production_only`): включённый — мягче;
//! - область: добавленный включающий шаблон и снятое исключение — шире;
//! - шаблон: не часть прежнего — мягче (короче или тот же шаблон строже или равен);
//! - вид меры сменился — мягче: параметры разных мер не сравниваются.

use crate::glob::widened;
use crate::measure::{MeasureBuf, MeasureOf};
use crate::pattern::Pattern;

/// Одна ослабленная ручка параметра меры.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loosening {
    /// Название ручки: `limit raised`, `scope widened`, …
    pub knob: &'static str,
    /// Что именно изменилось, коротко: `limit 500 -> 600`.
    pub detail: String,
}

fn knob(knob: &'static str, detail: String) -> Loosening {
    Loosening { knob, detail }
}

/// Рост числового параметра.
fn raised(name: &str, old: usize, new: usize) -> Option<Loosening> {
    (new > old).then(|| knob("limit raised", format!("{name} {old} -> {new}")))
}

impl MeasureBuf {
    /// Ручки, которые изменение этой меры в `newer` ослабляет; пусто — `newer` не мягче. Меры
    /// сравниваются как две версии одного правила: вид меры, сменившийся целиком, — одна ручка.
    pub fn loosened_by(&self, newer: &MeasureBuf) -> Vec<Loosening> {
        if self == newer {
            return Vec::new();
        }
        match (self, newer) {
            (
                MeasureOf::FileLines { limit, test_limit },
                MeasureOf::FileLines {
                    limit: new_limit,
                    test_limit: new_test_limit,
                },
            ) => [
                raised("limit", *limit, *new_limit),
                raised("test_limit", *test_limit, *new_test_limit),
            ]
            .into_iter()
            .flatten()
            .collect(),
            (MeasureOf::PubModCount { max }, MeasureOf::PubModCount { max: new_max }) => {
                raised("max", *max, *new_max).into_iter().collect()
            }
            (
                MeasureOf::ForbiddenPattern {
                    pattern,
                    scope,
                    production_only,
                },
                MeasureOf::ForbiddenPattern {
                    pattern: new_pattern,
                    scope: new_scope,
                    production_only: new_production_only,
                },
            ) => {
                let mut out = Vec::new();
                if !is_stricter_or_equal(new_pattern, pattern) {
                    out.push(knob(
                        "pattern changed",
                        format!("`{}` -> `{}`", shown(pattern), shown(new_pattern)),
                    ));
                }
                out.extend(
                    widened(scope, new_scope)
                        .into_iter()
                        .map(|detail| knob("scope widened", detail)),
                );
                if !production_only && *new_production_only {
                    out.push(knob("production_only enabled", "false -> true".to_owned()));
                }
                out
            }
            // Меры без параметров равны сами себе (отсёк `==` выше), а разные виды не сравниваются.
            (old, new) => vec![knob(
                "measure changed",
                format!("{} -> {}", old.kind(), new.kind()),
            )],
        }
    }
}

/// Новый шаблон — непрерывная часть прежнего, значит, ловит всё, что ловил прежний. Шаблон,
/// который не разобрать, строже не считается.
fn is_stricter_or_equal(new: &str, old: &str) -> bool {
    match (Pattern::parse(new), Pattern::parse(old)) {
        (Ok(new), Ok(old)) => new.is_part_of(&old),
        _ => false,
    }
}

/// Шаблон в каноническом виде для сообщения; не разбираемый показывается как есть.
fn shown(pattern: &str) -> String {
    Pattern::parse(pattern).map_or_else(|_| pattern.to_owned(), |p| p.display())
}
