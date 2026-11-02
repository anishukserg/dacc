use crate::taxonomy::Subsystem;
use dacc_core::taxon;
use dacc_work::Level;

dacc_work::level!("level-frozen-docs",
    subsystem: taxon!(Subsystem, Docs),
    level: Level::L0,
);
