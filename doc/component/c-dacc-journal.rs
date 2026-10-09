use crate::taxonomy::{Subsystem, Team};
use dacc_core::{taxon, NonEmptyStr};
use dacc_work::RulesEntry;

dacc_work::component!("c-dacc-journal",
    member: crate::workspace::dacc_journal,
    subsystem: taxon!(Subsystem, Work),
    owner: taxon!(Team, Core),
    rules: RulesEntry::Exempt {
        reason: NonEmptyStr::new("check_crate!() is not wired yet (work w-file-size-rule)"),
    },
);
