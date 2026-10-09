use crate::taxonomy::{Subsystem, Team};
use dacc_core::taxon;
use dacc_work::RulesEntry;

dacc_work::component!("c-dacc-derive",
    member: crate::workspace::dacc_derive,
    subsystem: taxon!(Subsystem, Scan),
    owner: taxon!(Team, Core),
    rules: RulesEntry::Macro,
);
