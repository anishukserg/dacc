use crate::taxonomy::Subsystem;
use dacc_core::taxon;
use dacc_work::Level;

dacc_work::level!("level-cli",
    subsystem: taxon!(Subsystem, Cli),
    level: Level::L4,
);
