use crate::taxonomy::{channel, Subsystem};
use dacc_core::{nonempty_str, taxon};
use dacc_knowledge::{Breaking, DocStatus};

dacc_knowledge::adr!(
    title: "Ломающее решение образца",
    status: DocStatus::Active,
    introduces_norm: false,
    channel: channel::Public,
    subsystems: &[taxon!(Subsystem, Core), taxon!(Subsystem, Docs)],
    context: r"Замещает прежнее решение.",
    decision: r"Новое правило с шагами миграции.",
    trade_offs: &["Плюс: проще", "Минус: миграция"],
    constraints: &["Шаги миграции непусты по типу."],
    authors: nonempty_str!["Образец", "Второй автор"],
    decided_at: dacc_core::date!(2026, 11, 1),
    breaking: Breaking::Yes {
        migration: nonempty_str!["Переписать записи по новому правилу", "Пересобрать реестр"],
    },
    code_refs: &[],
    related_rfcs: &[crate::rfc::rfc_2026_001, crate::rfc::rfc_2026_002],
);
