//! Раздел `review snapshots` команды status (работа w-review-snapshot-ref):
//! работы, чей снимок для проверки лежит под `refs/dacc/reviewed/<работа>` и
//! ждёт проверяющего и приземления. Ссылка работы, которой нет в плане или
//! которая завершена, ожидающей не считается: приземление и `work drop`
//! снимают ссылку сами, а остаток от них — не повод для действия.

use super::{item, plan_works, Item};
use crate::review_snapshot;
use crate::work::{short, Context, Refusal};

/// Элементы раздела по порядку имён ссылок.
pub(super) fn items(context: &Context) -> Result<Vec<Item>, Refusal> {
    let works = plan_works(context)?;
    let mut out = Vec::new();
    for snapshot in review_snapshot::all(&context.repo) {
        let in_plan = works.iter().any(|(id, _)| *id == snapshot.work);
        if !in_plan || context.journal.stage(&snapshot.work).is_finished() {
            continue;
        }
        out.push(item(
            &format!(
                "{} snapshot {} awaits a review",
                snapshot.work,
                short(&snapshot.sha)
            ),
            &[
                ("id", &snapshot.work),
                ("state", "review snapshot"),
                ("sha", &snapshot.sha),
            ],
        ));
    }
    Ok(out)
}
