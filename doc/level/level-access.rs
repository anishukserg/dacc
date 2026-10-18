use crate::taxonomy::Subsystem;
use dacc_core::taxon;
use dacc_work::Level;

dacc_work::level!("level-access",
    subsystem: taxon!(Subsystem, Access),
    level: Level::L4,
);
