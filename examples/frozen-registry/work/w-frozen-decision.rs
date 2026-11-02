use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-frozen-decision",
    title: NonEmptyStr::new("Работа по решению"),
    slice: crate::slice::s_frozen_done,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_001),
    taxon: taxon!(Subsystem, Core),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Решение реализовано."),
);
