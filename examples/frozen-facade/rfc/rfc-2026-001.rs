use crate::taxonomy::{channel, Subsystem};
use dacc::{nonempty_str, taxon, DocStatus};

dacc::rfc!(
    title: "Спецификация образца фасада",
    introduces_norm: false,
    channel: channel::Public,
    target: &[taxon!(Subsystem, Core)],
    goal: r"
        Реестр, у которого единственная зависимость от DACC — фасад, собирается каждым выпуском 1.x.
    ",
    input_contract: r"
        Файлы реестра: записи, журнал, таксономия, разметка кода.
    ",
    output_contract: r"
        Реестр собирается, ссылки резолвятся, константные проверки проходят.
    ",
    invariants: nonempty_str!["Порождённый код не называет крейтов слоёв прямо."],
    authors: nonempty_str!["Образец"],
    decided_at: dacc::date!(2026, 11, 2),
    decided_by: &[crate::adr::adr_2026_001],
    status: DocStatus::Active;
);
