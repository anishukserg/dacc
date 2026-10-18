//! Снятие размеченного блока Upgrade notes — ручка ослабления (ADR-2026-061,
//! работа w-upgrade-notes-generated). Шаг калитки `changelog` требует блок у
//! каждого выпуска записей `upgrade!`, который не старше самого старого
//! размеченного блока ([`crate::changelog_emit`]); выпуски старше — рукописная
//! история, её не судят. Поэтому снять самый старый блок значит тихо сузить, что
//! судится, а снять любой блок — спрятать отказ шага.
//!
//! Блок, который был в родителе и которого нет в коммите, — ослабление, названное
//! версией: `changelog block removed (1.0.0)`. Снятием считается всё, после чего
//! блок не читается: метки удалены, строка перестала быть меткой (отступ, иной
//! текст), версия метки сменена, файл удалён. Добавление блока, правка прозы и
//! содержимого блока свободны: содержимое блока судит калитка как свежесть.
//!
//! Файл, чьи метки не разобрать, с любой стороны ручки не даёт: его отказывает
//! шаг калитки (`changelog-block`), а ручка не гадает о блоках, которых не видит.

use super::Sides;
use crate::changelog_emit::{versions, FILE};

/// Блоки, снятые коммитом, по порядку в родителе: по ручке на версию.
pub(super) fn knobs(sides: &Sides, changed: &[String]) -> Vec<String> {
    if !changed.iter().any(|path| path == FILE) {
        return Vec::new();
    }
    let Some(before) = sides.before(FILE).and_then(|text| versions(&text)) else {
        return Vec::new();
    };
    let after = match sides.after(FILE) {
        None => Vec::new(),
        Some(text) => match versions(&text) {
            Some(after) => after,
            None => return Vec::new(),
        },
    };
    removed(&before, &after)
}

/// Версии, что были среди `before` и пропали из `after`.
fn removed(before: &[String], after: &[String]) -> Vec<String> {
    before
        .iter()
        .filter(|version| !after.contains(version))
        .map(|version| format!("changelog block removed ({version})"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn only_a_version_that_disappears_is_named() {
        let was = list(&["1.1.0", "1.0.0"]);
        assert_eq!(
            removed(&was, &list(&["1.1.0"])),
            ["changelog block removed (1.0.0)"]
        );
        assert_eq!(
            removed(&was, &list(&["1.1.1", "1.0.0"])),
            ["changelog block removed (1.1.0)"]
        );
        assert_eq!(
            removed(&was, &[]),
            [
                "changelog block removed (1.1.0)",
                "changelog block removed (1.0.0)"
            ]
        );
        // Добавление и перестановка блоков ничего не снимают.
        assert!(removed(&was, &list(&["1.2.0", "1.0.0", "1.1.0"])).is_empty());
        assert!(removed(&[], &was).is_empty());
    }
}
