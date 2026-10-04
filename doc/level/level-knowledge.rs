use crate::taxonomy::Subsystem;
use dacc_core::taxon;
use dacc_work::Level;

dacc_work::level!("level-knowledge",
    subsystem: taxon!(Subsystem, Knowledge),
    level: Level::L1,
);
