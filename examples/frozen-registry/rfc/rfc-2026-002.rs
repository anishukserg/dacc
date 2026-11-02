use crate::taxonomy::{channel, Subsystem};
use dacc_core::{nonempty_str, taxon};
use dacc_knowledge::DocStatus;

dacc_knowledge::rfc!(
    title: "Черновик спецификации образца",
    status: DocStatus::Draft,
    introduces_norm: false,
    channel: channel::Public,
    target: &[taxon!(Subsystem, Core), taxon!(Subsystem, Docs)],
    goal: r"Второй вид статуса спецификации.",
    input_contract: r"Нет.",
    output_contract: r"Нет.",
    invariants: nonempty_str!["Черновик ничего не обещает.", "Статус Draft собирается."],
    authors: nonempty_str!["Образец", "Второй автор"],
    decided_at: dacc_core::date!(2026, 11, 2),
    decided_by: &[],
);
