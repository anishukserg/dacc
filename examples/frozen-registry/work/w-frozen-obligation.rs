use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-frozen-obligation",
    title: NonEmptyStr::new("Погашение обязательства"),
    slice: crate::slice::s_frozen_open,
    origin: WorkOrigin::Obligation(crate::obligation::o_frozen_self),
    taxon: taxon!(Subsystem, Core),
    radius: BlastRadius::Irreversible,
    outcome: NonEmptyStr::new("Обязательство погашено."),
);
