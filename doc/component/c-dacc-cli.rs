use crate::taxonomy::{Subsystem, Team};
use dacc_core::taxon;
use dacc_work::RulesEntry;

dacc_work::component!("c-dacc-cli",
    member: crate::workspace::dacc_cli,
    subsystem: taxon!(Subsystem, Cli),
    owner: taxon!(Team, Core),
    rules: RulesEntry::Macro,
);
