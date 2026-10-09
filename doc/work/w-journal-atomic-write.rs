use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-journal-atomic-write",
    title: NonEmptyStr::new("Атомарная запись журнала"),
    slice: crate::slice::s_journal_concurrency,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_journal_torn_write,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Запись journal.toml — временный файл, синхронизация, замена переименованием; команды работы отказывают на незакоммиченных событиях журнала в рабочем дереве; тест на оставленные незакоммиченные события."
    ),
);
