use crate::taxonomy::{channel, Subsystem};
use dacc_core::{nonempty_str, taxon};
use dacc_knowledge::{Breaking, DocStatus};

dacc_knowledge::adr!(
    title: "Решение образца",
    status: DocStatus::Active,
    introduces_norm: true,
    channel: channel::Public,
    subsystems: &[taxon!(Subsystem, Core)],
    context: r"
        Проекты правили свои записи при каждом выпуске.
    ",
    decision: r"
        Записи в форме 1.1 собираются каждым выпуском 1.x. Ссылка на разметку
        [frozen-attack] в прозе резолвится при сборке.
    ",
    trade_offs: &["Плюс: проект не правит записи", "Минус: форма заморожена"],
    constraints: &["Обязательный набор полей не растёт в пределах major."],
    authors: nonempty_str!["Образец"],
    decided_at: dacc_core::date!(2026, 11, 2),
    breaking: Breaking::No,
    code_refs: &[crate::anchor::frozen_attack],
    related_rfcs: &[crate::rfc::rfc_2026_001],
);
