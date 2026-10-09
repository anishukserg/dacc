use crate::taxonomy::{Subsystem, Team};
use dacc_core::{taxon, NonEmptyStr};
use dacc_work::RulesEntry;

dacc_work::component!("c-dacc-cli",
    member: crate::workspace::dacc_cli,
    subsystem: taxon!(Subsystem, Cli),
    owner: taxon!(Team, Core),
    rules: RulesEntry::Exempt {
        reason: NonEmptyStr::new("check_crate!() is not wired yet (work w-file-size-rule)"),
    },
);
