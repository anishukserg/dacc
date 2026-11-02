use crate::taxonomy::Subsystem;
use dacc_core::taxon;
use dacc_work::Level;

dacc_work::level!("level-frozen-core",
    subsystem: taxon!(Subsystem, Core),
    level: Level::L2,
);
