use crate::taxonomy::{Subsystem, Team};
use dacc_core::taxon;
use dacc_work::RulesEntry;

dacc_work::component!("c-dacc-work",
    member: crate::workspace::dacc_work,
    subsystem: taxon!(Subsystem, Work),
    owner: taxon!(Team, Core),
    rules: RulesEntry::Macro,
);
