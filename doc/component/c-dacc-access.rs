use crate::taxonomy::{Subsystem, Team};
use dacc_core::taxon;
use dacc_work::RulesEntry;

dacc_work::component!("c-dacc-access",
    member: crate::workspace::dacc_access,
    subsystem: taxon!(Subsystem, Access),
    owner: taxon!(Team, Core),
    rules: RulesEntry::Macro,
);
