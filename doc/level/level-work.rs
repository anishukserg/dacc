use crate::taxonomy::Subsystem;
use dacc_core::taxon;
use dacc_work::Level;

dacc_work::level!("level-work",
    subsystem: taxon!(Subsystem, Work),
    level: Level::L2,
);
