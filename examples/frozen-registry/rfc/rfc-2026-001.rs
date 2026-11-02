use crate::taxonomy::{channel, Subsystem};
use dacc_core::{nonempty_str, taxon};
use dacc_knowledge::DocStatus;

dacc_knowledge::rfc!(
    title: "Спецификация образца",
    status: DocStatus::Active,
    introduces_norm: true,
    channel: channel::Public,
    target: &[taxon!(Subsystem, Core)],
    goal: r"
        Запись, написанная в форме 1.1, собирается каждым выпуском 1.x.
    ",
    input_contract: r"
        Файлы реестра: записи, журнал, таксономия.
    ",
    output_contract: r"
        Реестр собирается, ссылки резолвятся, константные проверки проходят.
    ",
    invariants: nonempty_str!["Обязательный набор полей записи не растёт в пределах major."],
    authors: nonempty_str!["Образец"],
    decided_at: dacc_core::date!(2026, 11, 2),
    decided_by: &[crate::adr::adr_2026_001],
);
