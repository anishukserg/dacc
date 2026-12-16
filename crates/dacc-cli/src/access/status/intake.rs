//! Раздел `intakes` команды status (работа w-intake-ttl): открытые заявки,
//! срок которых истёк или наступит в пределах
//! [`NEAR_DAYS`](crate::gate::intake::NEAR_DAYS) дней.
//!
//! День отсчёта — бо́льшая из дат коммитера HEAD и его родителя, тот же
//! источник, что у шага калитки по умолчанию: ответ не зависит от часов. Истёкшие идут первыми, дальше — по
//! возрастанию срока. Нет записей или даты — раздел пуст; нечитаемая запись
//! названа элементом, как нарушение правил.

use super::{item, Item};
use crate::config::Config;
use crate::gate::intake::{date::judged_day, read_all, Standing};
use std::path::Path;

/// Команда, которая называет истёкшие заявки полным перечнем.
pub(super) const FIX: &str = "cargo dacc gate";

/// Элементы раздела и число истёкших (от них зависит следующая команда).
pub(super) fn items(root: &Path, config: &Config) -> (Vec<Item>, usize) {
    let intakes = match read_all(root, config) {
        Ok(intakes) => intakes,
        Err(problem) => {
            let item = item(
                &format!("cannot be checked: {problem}"),
                &[("state", "unreadable"), ("problem", &problem)],
            );
            return (vec![item], 0);
        }
    };
    let Some(today) = judged_day(root, "HEAD") else {
        return (Vec::new(), 0);
    };
    let mut listed: Vec<(bool, i64, Item)> = Vec::new();
    for intake in &intakes {
        let due = intake.due.to_string();
        let (expired, key, text, state) = match intake.standing(today) {
            Standing::Expired(over) => (
                true,
                over,
                format!("{} expired {due} ({over} days over)", intake.id),
                "expired",
            ),
            Standing::Near(left) => (
                false,
                left,
                format!("{} due {due} (in {left} days)", intake.id),
                "near",
            ),
            Standing::Quiet => continue,
        };
        let pairs = [("id", intake.id.as_str()), ("state", state), ("due", &due)];
        listed.push((expired, key, item(&text, &pairs)));
    }
    // Истёкшие вперёд, самые давние первыми; близкие — самые скорые первыми.
    listed.sort_by_key(|(expired, key, _)| (!expired, if *expired { -key } else { *key }));
    let expired = listed.iter().filter(|(expired, ..)| *expired).count();
    (listed.into_iter().map(|(.., item)| item).collect(), expired)
}
