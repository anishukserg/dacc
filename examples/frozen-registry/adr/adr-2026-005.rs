use crate::taxonomy::channel;
use dacc_core::nonempty_str;
use dacc_knowledge::{Breaking, DocStatus};

dacc_knowledge::adr!(
    title: "Устаревшее решение образца",
    status: DocStatus::Deprecated,
    introduces_norm: false,
    channel: channel::Public,
    subsystems: &[],
    context: r"Статус Deprecated.",
    decision: r"Решение отозвано без замены.",
    trade_offs: &[],
    constraints: &[],
    authors: nonempty_str!["Образец"],
    decided_at: dacc_core::date!(2026, 9, 1),
    breaking: Breaking::No,
    code_refs: &[],
    related_rfcs: &[],
);
