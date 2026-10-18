//! Порождённые пути проекта — `derived_paths` в `dacc.toml` (ADR-2026-066,
//! работа w-review-binds-tree). Различие в этих путях не обесценивает проверку
//! `review!`, привязанную к дереву, поэтому каждый новый путь прощает правку,
//! которой проверяющий мог не видеть: добавление пути — ручка ослабления, и
//! `Dacc-Loosen` с правом loosen нужен, чтобы замаскировать код порождённым
//! каталогом. Снятие пути ужесточает.

use crate::config::Config;

/// Ключ в `dacc.toml`; ручки названы им.
const KEY: &str = "derived_paths";

/// Ручки между двумя настройками: пути, которых прежде не было в списке. Пустой
/// прежний список — все пути новые, в том числе первое объявление ключа.
pub(super) fn knobs(old: &Config, new: &Config) -> Vec<String> {
    new.derived_paths
        .iter()
        .filter(|path| !old.derived_paths.contains(path))
        .map(|path| format!("{KEY} widened: {path} no longer makes a review stale"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(paths: &[&str]) -> Config {
        Config {
            derived_paths: paths.iter().map(|path| (*path).to_owned()).collect(),
            ..Config::default()
        }
    }

    #[test]
    fn only_a_new_path_loosens() {
        let knobs = |from: &[&str], to: &[&str]| knobs(&with(from), &with(to));
        assert_eq!(
            knobs(&[], &["site/src"]),
            ["derived_paths widened: site/src no longer makes a review stale"]
        );
        assert_eq!(knobs(&["site/src"], &["site/src", "gen"]).len(), 1);
        assert!(knobs(&["site/src", "gen"], &["site/src"]).is_empty());
        assert!(knobs(&["gen"], &["gen"]).is_empty());
        assert!(knobs(&[], &[]).is_empty());
    }
}
