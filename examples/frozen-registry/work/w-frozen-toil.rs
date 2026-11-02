use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-frozen-toil",
    title: NonEmptyStr::new("Рутина"),
    slice: crate::slice::s_frozen_done,
    origin: WorkOrigin::Toil {
        justification: NonEmptyStr::new("Правка без архитектурного следа."),
    },
    taxon: taxon!(Subsystem, Docs),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Правка внесена."),
);
