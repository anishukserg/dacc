use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-frozen-retire",
    title: NonEmptyStr::new("Уборка замещённого"),
    slice: crate::slice::s_frozen_done,
    origin: WorkOrigin::Retirement(crate::superseded::adr_2026_002),
    taxon: taxon!(Subsystem, Core),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Код замещённого решения убран."),
);
