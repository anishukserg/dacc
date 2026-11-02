use crate::taxonomy::Subsystem;
use dacc::{taxon, BlastRadius, NonEmptyStr, WorkOrigin};

dacc::work!("w-facade-decision",
    title: NonEmptyStr::new("Работа по решению образца фасада"),
    slice: crate::slice::s_facade_done,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_001),
    taxon: taxon!(Subsystem, Core),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Решение реализовано.");
);
