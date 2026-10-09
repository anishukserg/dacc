use crate::taxonomy::{Subsystem, Team};
use dacc_core::taxon;
use dacc_work::RulesEntry;

dacc_work::component!("c-dacc-knowledge",
    member: crate::workspace::dacc_knowledge,
    subsystem: taxon!(Subsystem, Knowledge),
    owner: taxon!(Team, Core),
    rules: RulesEntry::Macro,
);
