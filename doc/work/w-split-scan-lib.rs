use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-split-scan-lib",
    title: NonEmptyStr::new("Разбиение lib.rs скана"),
    slice: crate::slice::s_file_budget,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_040),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "crates/dacc-scan/src/lib.rs разбит до бюджета r-file-size без изменения порождаемого кода; запись известного долга удалена."
    ),
);
