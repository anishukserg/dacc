use crate::taxonomy::{Subsystem, Team};
use dacc_core::{taxon, NonEmptyStr};
use dacc_work::RulesEntry;

dacc_work::component!("c-dacc-core",
    member: crate::workspace::dacc_core,
    subsystem: taxon!(Subsystem, Methodology),
    owner: taxon!(Team, Core),
    rules: RulesEntry::Exempt {
        reason: NonEmptyStr::new(
            "dacc-core is the dependency-free base crate by design: the macro would give it a dependency (a proc-macro crate and dacc-rules)"
        ),
    },
);
