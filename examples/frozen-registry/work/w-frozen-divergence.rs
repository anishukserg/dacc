use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-frozen-divergence",
    title: NonEmptyStr::new("Работа над расхождением"),
    slice: crate::slice::s_frozen_open,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_001,
        limitation: crate::limitation::l_frozen,
    },
    taxon: taxon!(Subsystem, Core),
    radius: BlastRadius::Persistent,
    outcome: NonEmptyStr::new("Расхождение устранено или принято."),
);
