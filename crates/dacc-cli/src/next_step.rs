//! Следующая команда ритуала после удачного коммита (ADR-2026-064): строка
//! `next:` перед вердиктом. Шаг выводится из трейлера основания сообщения и
//! состояния журнала рабочего дерева; всё, что не читается, молча даёт `None`
//! — подсказка не должна превращать удачный коммит в отказ.

use crate::message_rules::{work_line, SLICE_TRAILER, WORK_TRAILER};
use crate::work::{work_number, Context};
use dacc_journal::Stage;

/// Команда допуска следующей работы.
const WORK_NEXT: &str = "cargo dacc work next";

/// Значение трейлера `key` сообщения.
pub(crate) fn trailer<'a>(message: &'a str, key: &str) -> Option<&'a str> {
    message
        .lines()
        .find_map(|line| line.strip_prefix(key))
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

/// Что коммит записал, если не содержание работы.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Содержание: код, тесты, документы.
    Content,
    /// Событие журнала.
    Journal,
    /// Только записи работ реестра: плановый коммит основанием приземления не
    /// служит.
    Planning,
}

/// Что делать после коммита сообщения `message` вида `kind`.
pub(crate) fn after_commit(message: &str, kind: Kind) -> Option<String> {
    let journal_commit = kind == Kind::Journal;
    let context = Context::open().ok()?;
    if let Some(slice) = trailer(message, SLICE_TRAILER) {
        return context
            .journal
            .closed_slices
            .contains_key(slice)
            .then(|| WORK_NEXT.to_owned());
    }
    let id = trailer(message, WORK_TRAILER)?;
    let number = work_number(id).ok()?;
    let record = context.work(id).ok()?;
    let implement = format!("implement {id}, then cargo dacc work done {id}");
    match context.journal.stage(&number) {
        Stage::Planned | Stage::Started if kind == Kind::Planning => Some(implement),
        Stage::Started if journal_commit => Some(format!(
            "implement {id}, commit it with the trailer \"{trailer}\" (cargo dacc commit -F <message-file> -- <paths>), then cargo dacc work land {id}",
            trailer = work_line(id)
        )),
        Stage::Planned | Stage::Started => Some(land_step(&context, id)),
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
            if open || closed {
                return Some(WORK_NEXT.to_owned());
            }
            // Закрытие среза, которое не удалось бы, не предлагается: сначала
            // устраняется причина (та же проверка, что у `slice close`).
            let close = format!("cargo dacc slice close {slice}");
            Some(match crate::work_close::check_closable(&context, &slice, &slice) {
                Ok(_) => close,
                Err(refusal) => format!("fix {}, then {close}", refusal.reason()),
            })
        }
    }
}

/// Посадка работы `id` после коммита с её трейлером. Пока `admission_approved_through` не задан ни в
/// дереве, ни в истории, а выдача прав неприземлена, `work land` откажет кодом `unlanded-grant`:
/// следующий шаг — начальное приземление (запись `u-1-0-0-admission-approved-through`). Права
/// читаются в родителе коммита, как их читает посадка; ту же проверку и тот же текст причины, что у
/// отказа, использует совет `fix:`. Права, которые не прочитать, шаг не меняют.
fn land_step(context: &Context, id: &str) -> String {
    let stuck = crate::access::admission::rights_in_force(&context.repo, "HEAD^")
        .err()
        .is_some_and(|refusal| {
            refusal.code() == crate::code::UNLANDED_GRANT
                && refusal.reason().contains(crate::hint::NO_BOUNDARY)
        });
    if stuck {
        crate::hint::initial_landing(id)
    } else {
        format!("cargo dacc work land {id}")
    }
}
