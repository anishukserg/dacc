use crate::taxonomy::{Subsystem, Team};
use dacc_core::{taxon, NonEmptyStr};
use dacc_work::RulesEntry;

dacc_work::component!("c-dacc-rules-macro",
    member: crate::workspace::dacc_rules_macro,
    subsystem: taxon!(Subsystem, Scan),
    owner: taxon!(Team, Core),
    rules: RulesEntry::Exempt {
        reason: NonEmptyStr::new("check_crate!() is not wired yet (work w-file-size-rule)"),
    },
);
