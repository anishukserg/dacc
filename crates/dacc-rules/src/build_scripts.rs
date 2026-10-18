//! Мера `BuildScripts { allowed }` (решение 68, срез s-workspace-graph): build-скрипт (`build.rs`)
//! разрешён только членам рабочего пространства, названным в `allowed`; у остальных `build=no`.
//!
//! Мера графа: её судит скан реестра по снимку (`MeasureOf::is_graph`), а не `check_crate`. Здесь —
//! то, что не выразить типом: имена членов и что в изменении меры ослабляет правило. Сверка членов
//! снимка с перечнем — в скане (`dacc-scan`, `graph/scripts.rs`) и в `const` суждении `dacc-work`.
//!
//! **Перечень.** Имена пакетов без повторов; порядок записи значения не имеет. Пустой перечень
//! законен и строже всех: build-скриптов нет ни у кого. Это перечень разрешений, а не долга: у меры
//! нет `known`, а разрешённый член без build-скрипта — устаревшее разрешение, и храповик двусторонний,
//! как у остальных мер: пока оно в перечне, build-скрипт у этого члена появился бы без ручки.
//!
//! **Ослабление.** Новое имя в `allowed` — ослабление: build-скрипт у этого члена теперь можно. Ручка
//! называет имя, по одной на каждое добавленное. Убрать имя и переставить имена — строже или то же.

use crate::edges::is_package_name;
use crate::Loosening;

/// Проверка перечня, которую не выразить типом. Ошибка называет параметр `allowed` и имя.
pub(crate) fn check(allowed: &[String]) -> Result<(), String> {
    let mut seen: Vec<&str> = Vec::new();
    for name in allowed {
        if !is_package_name(name) {
            return Err(format!(
                "parameter `allowed`: `{name}` is not a package name (letters, digits, `-` and `_`, not starting with a digit)"
            ));
        }
        if seen.contains(&name.as_str()) {
            return Err(format!(
                "parameter `allowed`: member `{name}` is listed twice"
            ));
        }
        seen.push(name);
    }
    Ok(())
}

/// Ручки, которые правка перечня ослабляет: по одной на каждое добавленное имя, в порядке записи.
pub(crate) fn widened(old: &[String], new: &[String]) -> Vec<Loosening> {
    new.iter()
        .filter(|name| !old.contains(name))
        .map(|name| Loosening {
            knob: "allowed widened",
            detail: format!("added `{name}`"),
        })
        .collect()
}
