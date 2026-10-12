//! Понижение объявленного уровня — ручка ослабления (ADR-2026-061 и 065,
//! работа w-level-executor). Уровень подсистемы проверяет калитка, поэтому
//! понижение прячет её отказ: `level: Level::L3` → `Level::L2` ослабляет, а
//! повышение свободно — калитка тут же потребует выполненных требований.
//! Удаление записи — понижение до «не объявлено»: иначе уровень снимался бы
//! удалением файла.
//!
//! Подсистемы сравниваются по изменённым файлам `level/`, а не по файлам:
//! переезд записи той же подсистемы в другой файл ничего не снижает.

use super::Sides;
use crate::config::Config;
use crate::level::{parse, Declared, Level};
use std::collections::BTreeMap;

/// Высший уровень каждой подсистемы среди записей.
fn highest(records: &[Declared]) -> BTreeMap<&str, Level> {
    let mut out = BTreeMap::new();
    for record in records {
        let slot = out.entry(record.subsystem.as_str()).or_insert(Level::L0);
        *slot = (*slot).max(record.level);
    }
    out
}

/// Ручки между наборами записей до и после: подсистема, чей высший уровень
/// снизился или чья запись исчезла.
fn lowered(before: &[Declared], after: &[Declared]) -> Vec<String> {
    let now = highest(after);
    highest(before)
        .into_iter()
        .filter_map(|(subsystem, was)| {
            let to = now.get(subsystem).copied();
            match to {
                Some(level) if level >= was => None,
                Some(level) => Some(format!(
                    "level {subsystem}: lowered ({} → {})",
                    was.name(),
                    level.name()
                )),
                None => Some(format!(
                    "level {subsystem}: lowered ({} → none)",
                    was.name()
                )),
            }
        })
        .collect()
}

/// Понижения, внесённые коммитом в записи `level/`. Запись, которую не
/// разобрать, ничего не понижает: её отказывает шаг калитки, а не ручка.
pub(super) fn knobs(sides: &Sides, config: &Config, changed: &[String]) -> Vec<String> {
    let prefix = format!("{}/level/", config.doc);
    let (mut before, mut after) = (Vec::new(), Vec::new());
    for path in changed {
        let Some(id) = path
            .strip_prefix(&prefix)
            .and_then(|file| file.strip_suffix(".rs"))
            .filter(|id| !id.contains('/'))
        else {
            continue;
        };
        before.extend(sides.before(path).and_then(|text| parse(id, &text).ok()));
        after.extend(sides.after(path).and_then(|text| parse(id, &text).ok()));
    }
    lowered(&before, &after)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn declared(id: &str, subsystem: &str, level: Level) -> Declared {
        Declared {
            id: id.into(),
            subsystem: subsystem.into(),
            level,
        }
    }

    #[test]
    fn only_a_lower_or_a_missing_declaration_loosens() {
        let was = [declared("a", "cli", Level::L3)];
        assert_eq!(
            lowered(&was, &[declared("a", "cli", Level::L2)]),
            ["level cli: lowered (L3 → L2)"]
        );
        assert_eq!(lowered(&was, &[]), ["level cli: lowered (L3 → none)"]);
        assert!(lowered(&was, &[declared("a", "cli", Level::L4)]).is_empty());
        assert!(lowered(&was, &[declared("a", "cli", Level::L3)]).is_empty());
        assert!(lowered(&[], &was).is_empty(), "новая запись ужесточает");
    }

    #[test]
    fn moving_a_record_to_another_file_lowers_nothing() {
        let was = [declared("old", "cli", Level::L2)];
        let now = [declared("new", "cli", Level::L2)];
        assert!(lowered(&was, &now).is_empty());
        // Но подсистема, перенесённая на более низкий уровень, — понижение.
        let now = [declared("new", "cli", Level::L1)];
        assert_eq!(lowered(&was, &now), ["level cli: lowered (L2 → L1)"]);
    }
}
