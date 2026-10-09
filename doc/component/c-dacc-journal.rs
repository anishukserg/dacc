use crate::taxonomy::{Subsystem, Team};
use dacc_core::taxon;
use dacc_work::RulesEntry;

dacc_work::component!("c-dacc-journal",
    member: crate::workspace::dacc_journal,
    subsystem: taxon!(Subsystem, Work),
    owner: taxon!(Team, Core),
    rules: RulesEntry::Macro,
);
