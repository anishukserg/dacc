//! Следующая команда ритуала после удачного коммита (ADR-2026-064): строка
//! `next:` перед вердиктом. Шаг выводится из трейлера основания сообщения и
//! состояния журнала рабочего дерева; всё, что не читается, молча даёт `None`
//! — подсказка не должна превращать удачный коммит в отказ.

use crate::work::{work_number, Context};
use dacc_journal::Stage;

/// Команда допуска следующей работы.
const WORK_NEXT: &str = "cargo dacc work next";

/// Значение трейлера `key` сообщения.
fn trailer<'a>(message: &'a str, key: &str) -> Option<&'a str> {
    message
        .lines()
        .find_map(|line| line.strip_prefix(key))
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

/// Что делать после коммита сообщения `message`. `journal_commit` — коммит
/// записал событие журнала, а не содержание работы.
pub(crate) fn after_commit(message: &str, journal_commit: bool) -> Option<String> {
    let context = Context::open().ok()?;
    if let Some(slice) = trailer(message, "Dacc-Slice:") {
        return context
            .journal
            .closed_slices
            .contains_key(slice)
            .then(|| WORK_NEXT.to_owned());
    }
    let id = trailer(message, "Dacc-Work:")?;
    let number = work_number(id).ok()?;
    let record = context.work(id).ok()?;
    match context.journal.stage(&number) {
        Stage::Planned => Some(format!("cargo dacc work land {id}")),
        Stage::Started if journal_commit => Some(format!(
            "implement {id}, commit it with the trailer \"Dacc-Work: {id}\" (cargo dacc commit -F <message-file> -- <paths>), then cargo dacc work land {id}"
        )),
        Stage::Started => Some(format!("cargo dacc work land {id}")),
        Stage::Abandoned => Some(WORK_NEXT.to_owned()),
        Stage::Landed | Stage::LandedFromHistory => {
            let Some(slice) = record.slice else {
                return Some(WORK_NEXT.to_owned());
            };
            let works = context.works().ok()?;
            let open = works.iter().any(|(number, work)| {
                work.slice.as_deref() == Some(slice.as_str())
                    && !context.journal.stage(number).is_finished()
            });
            let closed = context.journal.closed_slices.contains_key(&slice);
            Some(if open || closed {
                WORK_NEXT.to_owned()
            } else {
                format!("cargo dacc slice close {slice}")
            })
        }
    }
}
