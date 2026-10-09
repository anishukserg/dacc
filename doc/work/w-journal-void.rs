use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-journal-void",
    title: NonEmptyStr::new("Событие void и команда journal void"),
    slice: crate::slice::s_journal_concurrency,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_journal_irreparable,
    },
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Событие void называет позицию отменяемого события и причину; свёртка исключает отменённое; cargo dacc journal void требует право приземления и отказывает, если без события свёртка не проходит иначе; тест на повтор landed после слияния."
    ),
);
