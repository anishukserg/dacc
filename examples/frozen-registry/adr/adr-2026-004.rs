use crate::taxonomy::channel;
use dacc_core::nonempty_str;
use dacc_knowledge::{Breaking, DocStatus};

dacc_knowledge::adr!(
    title: "Черновик решения образца",
    status: DocStatus::Draft,
    introduces_norm: false,
    channel: channel::Public,
    subsystems: &[],
    context: r"Статус Draft.",
    decision: r"Решение ещё не принято.",
    trade_offs: &[],
    constraints: &[],
    authors: nonempty_str!["Образец"],
    decided_at: dacc_core::date!(2026, 11, 2),
    breaking: Breaking::No,
    code_refs: &[],
    related_rfcs: &[],
);
