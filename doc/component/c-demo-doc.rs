use crate::taxonomy::{Subsystem, Team};
use dacc_core::taxon;
use dacc_work::RulesEntry;

dacc_work::component!("c-demo-doc",
    member: crate::workspace::demo_doc,
    subsystem: taxon!(Subsystem, Methodology),
    owner: taxon!(Team, Core),
    rules: RulesEntry::Macro,
);
