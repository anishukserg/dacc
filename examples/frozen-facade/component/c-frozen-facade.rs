use crate::taxonomy::{Subsystem, Team};
use dacc::{taxon, RulesEntry};

dacc::component!("c-frozen-facade",
    member: crate::workspace::frozen_facade,
    subsystem: taxon!(Subsystem, Core),
    owner: taxon!(Team, Core),
    rules: RulesEntry::Macro;
);
