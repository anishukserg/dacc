use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-journal-position-order",
    title: NonEmptyStr::new("Свёртка по позиции события"),
    slice: crate::slice::s_journal_concurrency,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_journal_clock_order,
    },
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Свёртка упорядочивает события прежнего формата по имени файла, затем journal.toml по номеру записи как числу; свёртка текущего журнала DACC не меняется; тест на перекос часов и на номера 9 и 10."
    ),
);
