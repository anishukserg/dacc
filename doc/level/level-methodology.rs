use crate::taxonomy::Subsystem;
use dacc_core::taxon;
use dacc_work::Level;

dacc_work::level!("level-methodology",
    subsystem: taxon!(Subsystem, Methodology),
    level: Level::L2,
);
