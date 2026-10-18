use crate::taxonomy::Subsystem;
use dacc_core::taxon;
use dacc_work::Level;

dacc_work::level!("level-scan",
    subsystem: taxon!(Subsystem, Scan),
    level: Level::L4,
);
