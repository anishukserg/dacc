use crate::taxonomy::{channel, Subsystem};
use dacc::{nonempty_str, taxon, Breaking, DocStatus};

dacc::adr!(
    title: "Решение образца фасада",
    introduces_norm: true,
    channel: channel::Public,
    subsystems: &[taxon!(Subsystem, Core), taxon!(Subsystem, Docs)],
    context: r"
        Проект правил список include в lib.rs и держал зависимость от каждого крейта слоёв.
    ",
    decision: r"
        Реестр зависит только от фасада, а lib.rs подключает порождённое одной строкой. Ссылка
        на разметку [facade-attack] в прозе резолвится при сборке.
    ",
    trade_offs: &["Плюс: проект не правит lib.rs", "Минус: режим фасада выбирает точка входа"],
    constraints: &["Реестр на одном фасаде собирается каждым выпуском 1.x."],
    authors: nonempty_str!["Образец"],
    decided_at: dacc::date!(2026, 11, 2),
    breaking: Breaking::Yes {
        migration: nonempty_str!["Заменить прямые зависимости на dacc", "Заменить список include одной строкой"],
    },
    code_refs: &[crate::anchor::facade_attack],
    related_rfcs: &[crate::rfc::rfc_2026_001],
    status: DocStatus::Active;
);
