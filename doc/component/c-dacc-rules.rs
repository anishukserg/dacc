use crate::taxonomy::{Subsystem, Team};
use dacc_core::{taxon, NonEmptyStr};
use dacc_work::RulesEntry;

dacc_work::component!("c-dacc-rules",
    member: crate::workspace::dacc_rules,
    subsystem: taxon!(Subsystem, Scan),
    owner: taxon!(Team, Core),
    rules: RulesEntry::Exempt {
        reason: NonEmptyStr::new(
            "dacc-rules is the verdict code that check_crate!() calls: a call in its root would be a dependency cycle (dacc-rules-macro depends on dacc-rules)"
        ),
    },
);
