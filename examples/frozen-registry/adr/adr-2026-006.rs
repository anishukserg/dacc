use crate::taxonomy::{channel, Subsystem};
use dacc_core::{nonempty_str, taxon};
use dacc_knowledge::{Breaking, DocStatus};

// Единственная запись образца с секцией необязательных полей: `;` после
// обязательных полей, секция пуста. Статус стоит последним перед `;`, чтобы
// читатель записей, не отделивший `;` от значения, ошибся в статусе.
dacc_knowledge::adr!(
    title: "Решение образца с секцией необязательных полей",
    introduces_norm: false,
    channel: channel::Public,
    subsystems: &[taxon!(Subsystem, Core)],
    context: r"Секция после точки с запятой заморожена наравне с остальным.",
    decision: r"Пустая секция допустима.",
    trade_offs: &[],
    constraints: &[],
    authors: nonempty_str!["Образец"],
    decided_at: dacc_core::date!(2026, 11, 2),
    breaking: Breaking::No,
    code_refs: &[],
    related_rfcs: &[],
    status: DocStatus::Active;
);
