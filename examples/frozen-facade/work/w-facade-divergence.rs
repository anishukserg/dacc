use crate::taxonomy::Subsystem;
use dacc::{taxon, BlastRadius, NonEmptyStr, WorkOrigin};

dacc::work!("w-facade-divergence",
    title: NonEmptyStr::new("Работа над расхождением образца фасада"),
    slice: crate::slice::s_facade_open,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_001,
        limitation: crate::limitation::l_facade,
    },
    taxon: taxon!(Subsystem, Core),
    radius: BlastRadius::Persistent,
    outcome: NonEmptyStr::new("Расхождение устранено или принято.");
);
