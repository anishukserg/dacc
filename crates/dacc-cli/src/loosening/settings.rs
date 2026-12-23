//! Ручки настройки `dacc.toml` и защищённых файлов правил качества: сравнение настройки родителя с
//! настройкой дерева коммита. Ключи, которые судятся, — в модулях рядом, по одному на ключ (список
//! `harness_false_targets` судит общая функция списков [`super::limit::added`]); защищённые файлы —
//! [`super::quality`].

use super::{
    commit_test_profile, cutoff, debt_capacity, derived_paths, extra_steps, limit, quality,
    review_through, tests_floor, Sides,
};
use crate::config::Config;

/// Ручка: настройка родителя не разбирается, и коммит, который её меняет, ослабляет неведомое.
const UNREAD_PARENT: &str = "settings at the parent are not read (dacc.toml)";

/// Ручки настройки и защищённых файлов: `changed` — изменённые пути, `config` — настройка дерева.
/// `since_1_2` — судятся ли ручки 1.2 (`tests_floor`, `commit_test_profile`, `harness_false_targets`,
/// добавочные шаги, файлы правил качества): нет — только ручки 1.0 и 1.1 (`doctest_floor`, граница
/// привязки ревью, `debt_capacity`, `derived_paths`).
pub(super) fn knobs(
    sides: &Sides,
    config: &Config,
    changed: &[String],
    since_1_2: bool,
) -> Vec<String> {
    let mut out = Vec::new();
    if !changed.iter().any(|path| path == crate::layout::CONFIG) {
        if since_1_2 {
            out.extend(quality::knobs(sides, config, config, changed));
        }
        return out;
    }
    // Пол родителя, не заданный явно, — умолчание, а не принятый предел:
    // его первая явная запись ничего не снижает. Настройка родителя, которую нынешний
    // разбор не принимает (ключ, переименованный позже), — сама ручка: что она скрывает
    // (пол, границу, ёмкость долга), не узнать, и коммит, который её чинит, требует
    // `Dacc-Loosen` и держателя loosen, а не отказывает `tree-not-read`.
    let old = Config::read_tree(sides.dir, sides.parent).unwrap_or_else(|_| {
        out.push(UNREAD_PARENT.to_owned());
        Config::default()
    });
    if old.doctest_floor_exact && config.doctest_floor < old.doctest_floor {
        out.push(format!(
            "doctest_floor lowered: {} -> {}",
            old.doctest_floor, config.doctest_floor
        ));
    }
    out.extend(cutoff::knobs(sides.dir, &old, config));
    out.extend(review_through::knobs(sides.dir, &old, config));
    // Порядок ручек — порядок отказа: ручки 1.2 стоят там, где стояли, и пропускаются целиком.
    if since_1_2 {
        out.extend(commit_test_profile::knobs(&old, config));
        out.extend(tests_floor::knobs(&old, config));
        out.extend(
            limit::added(&old.harness_false_targets, &config.harness_false_targets).map(|name| {
                format!("harness_false_targets widened: {name} is run by the test step without a --list check")
            }),
        );
    }
    out.extend(debt_capacity::knobs(&old, config));
    out.extend(derived_paths::knobs(&old, config));
    if since_1_2 {
        out.extend(extra_steps::knobs(&old, config));
        out.extend(quality::knobs(sides, &old, config, changed));
    }
    out
}
