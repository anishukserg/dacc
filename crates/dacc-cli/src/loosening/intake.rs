//! Ручки ослабления по заявкам (ADR-2026-061 и 065, работа w-intake-ttl).
//! Срок заявки держит калитка, поэтому две правки прячут её отказ:
//!
//! - продление срока: сдвинуть `due` дальше значит отложить отказ калитки;
//!   сокращение срока — ужесточение и свободно;
//! - удаление открытой записи (или переименование: старый файл исчезает):
//!   открытая заявка уходит из реестра только исходом — `BecameWork`,
//!   `DecidedBy`, `Answered`, `Noted`, `Rejected`. Закрытую запись, с любым из
//!   этих исходов, удалять свободно: ручка относится только к `Open`.
//!
//! Заявка сравнивается с собой по файлу записи: новая запись ничего не
//! продлевает.

use super::Sides;
use crate::config::Config;
use crate::gate::intake::parse;

/// Продления сроков заявок, внесённые коммитом: по ручке на заявку.
pub(super) fn knobs(sides: &Sides, config: &Config, changed: &[String]) -> Vec<String> {
    let prefix = format!("{}/intake/", config.doc);
    let mut out = Vec::new();
    for path in changed {
        let Some(id) = path
            .strip_prefix(&prefix)
            .and_then(|file| file.strip_suffix(".rs"))
            .filter(|id| !id.contains('/'))
        else {
            continue;
        };
        let Some(before) = sides.before(path) else {
            continue;
        };
        let Some(after) = sides.after(path) else {
            if parse(id, &before).is_ok_and(|old| old.open) {
                out.push(format!("intake {id}: removed while open"));
            }
            continue;
        };
        // Запись, которую не разобрать, срока не продлевает: её отказывает
        // шаг калитки, а не ручка.
        if let (Ok(old), Ok(new)) = (parse(id, &before), parse(id, &after)) {
            if new.due > old.due {
                out.push(format!(
                    "intake {id}: due extended ({} → {})",
                    old.due, new.due
                ));
            }
        }
    }
    out
}
