use crate::taxonomy::{channel, Subsystem};
use dacc_core::{nonempty_str, taxon};
use dacc_knowledge::{Breaking, DocStatus};

dacc_knowledge::adr!(
    title: "Замещённое решение образца",
    status: DocStatus::SupersededBy(crate::adr::adr_2026_003),
    introduces_norm: false,
    channel: channel::Public,
    subsystems: &[taxon!(Subsystem, Core)],
    context: r"Старое решение, которое заместили.",
    decision: r"Прежнее правило.",
    trade_offs: &[],
    constraints: &[],
    authors: nonempty_str!["Образец"],
    decided_at: dacc_core::date!(2026, 10, 1),
    breaking: Breaking::No,
    code_refs: &[],
    related_rfcs: &[],
);
