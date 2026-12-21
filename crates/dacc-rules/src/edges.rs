//! Мера `BannedEdges { from, to, kinds, reason }` (решение 68, срез s-workspace-graph): запрещено
//! ребро зависимости члена `from` от члена `to` рабочего пространства, заданных видов или любого вида.
//!
//! Мера графа: её судит скан реестра по снимку, а не `check_crate` (`MeasureOf::is_graph`). Здесь —
//! то, что не выразить типом: параметры (имена членов, виды, причина) и что в изменении меры
//! ослабляет правило. Сверка ребёр снимка с мерой — в скане (`dacc-scan`, `graph.rs`) и в `const`
//! суждении `dacc-work`.
//!
//! **Виды.** `normal`, `build`, `dev`. Пустой список — запрещены все три; иначе только названные.
//! Порядок записи значения не имеет, повтор — отказ.
//!
//! **Причина обязательна.** Правило без причины не объясняет, чего оно просит, а тот, кто
//! ослабит его, не знает, что снимает. Пустая причина и причина из одних пробелов — отказ при
//! разборе.
//!
//! **Ослабление.** Правило мягче, если какое-то ребро, которое оно запрещало, теперь разрешено:
//! другая пара `from`, `to` (старая пара свободна целиком) или меньше запрещённых видов. Уточнение
//! причины ничего не разрешает.
//!
//! **Acyclic { kinds }** — вторая мера графа с видами: граф членов по рёбрам названных видов (пусто —
//! все три) не имеет цикла. Виды, проверка и ручка те же, что у запрета ребра: исключённый из проверки
//! вид — ослабление, потому что цикл, замкнутый им, больше не виден. Судит граф скан реестра.

use crate::Loosening;

/// Виды зависимости снимка рабочего пространства в порядке записей снимка.
const KINDS: [&str; 3] = ["normal", "build", "dev"];

/// Допустимое имя пакета cargo: буквы, цифры, `-` и `_`, не с цифры. Те же правила, что у имени
/// члена в снимке.
#[must_use]
pub fn is_package_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn member(parameter: &str, name: &str) -> Result<(), String> {
    if is_package_name(name) {
        return Ok(());
    }
    Err(format!(
        "parameter `{parameter}`: `{name}` is not a package name (letters, digits, `-` and `_`, not starting with a digit)"
    ))
}

/// Виды известны и не повторяются; пустой перечень допустим. Ошибка называет параметр `kinds`.
pub(crate) fn check_kinds(kinds: &[String]) -> Result<(), String> {
    let mut seen: Vec<&str> = Vec::new();
    for kind in kinds {
        if !KINDS.contains(&kind.as_str()) {
            return Err(format!(
                "parameter `kinds`: unknown dependency kind `{kind}` (normal, build or dev)"
            ));
        }
        if seen.contains(&kind.as_str()) {
            return Err(format!("parameter `kinds`: kind `{kind}` is listed twice"));
        }
        seen.push(kind);
    }
    Ok(())
}

/// Проверка параметров, которую не выразить типом. Ошибка называет параметр.
pub(crate) fn check(from: &str, to: &str, kinds: &[String], reason: &str) -> Result<(), String> {
    member("from", from)?;
    member("to", to)?;
    if from == to {
        return Err(format!(
            "parameter `to`: the edge goes from `{from}` to itself, and a member has no dependency on itself"
        ));
    }
    check_kinds(kinds)?;
    if reason.trim().is_empty() {
        return Err(
            "parameter `reason`: the reason is empty — say why the edge is banned".to_owned(),
        );
    }
    Ok(())
}

/// Запрещённые виды в порядке снимка: пустой список — все три.
fn banned(kinds: &[String]) -> Vec<&'static str> {
    KINDS
        .into_iter()
        .filter(|kind| kinds.is_empty() || kinds.iter().any(|named| named == kind))
        .collect()
}

/// Ручки, которые правка меры ослабляет: другое ребро (старое разрешено целиком) либо меньше
/// запрещённых видов. При другом ребре виды не сравниваются.
pub(crate) fn loosenings(
    (from, to, kinds): (&str, &str, &[String]),
    (new_from, new_to, new_kinds): (&str, &str, &[String]),
) -> Vec<Loosening> {
    if (from, to) != (new_from, new_to) {
        return vec![Loosening {
            knob: "edge changed",
            detail: format!("`{from} -> {to}` -> `{new_from} -> {new_to}`"),
        }];
    }
    narrowed(kinds, new_kinds).into_iter().collect()
}

/// Видов в проверке стало меньше: какой-то вид, что судился, больше не судится. Ручка называет
/// прежний и новый набор; пустой перечень — все три вида, порядок записи — не смена.
pub(crate) fn narrowed(kinds: &[String], new_kinds: &[String]) -> Option<Loosening> {
    let (old, new) = (banned(kinds), banned(new_kinds));
    if old.iter().all(|kind| new.contains(kind)) {
        return None;
    }
    Some(Loosening {
        knob: "kinds narrowed",
        detail: format!("`{}` -> `{}`", old.join(", "), new.join(", ")),
    })
}
