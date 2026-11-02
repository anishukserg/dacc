use crate::taxonomy::Subsystem;
use dacc::{taxon, Level};

dacc::level!("level-facade",
    subsystem: taxon!(Subsystem, Core),
    level: Level::L2;
);
