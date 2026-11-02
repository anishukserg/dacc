use crate::taxonomy::{Subsystem, Team};
use dacc_core::taxon;
use dacc_work::RulesEntry;

dacc_work::component!("c-frozen-registry",
    member: crate::workspace::frozen_registry,
    subsystem: taxon!(Subsystem, Methodology),
    owner: taxon!(Team, Core),
    rules: RulesEntry::Macro,
);
