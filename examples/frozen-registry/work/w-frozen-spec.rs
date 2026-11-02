use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-frozen-spec",
    title: NonEmptyStr::new("Работа по спецификации"),
    slice: crate::slice::s_frozen_done,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_001),
    taxon: taxon!(Subsystem, Core),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Спецификация реализована."),
);
