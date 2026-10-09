use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-split-journal-event",
    title: NonEmptyStr::new("Разбиение event.rs журнала"),
    slice: crate::slice::s_file_budget,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_040),
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "crates/dacc-journal/src/event.rs разбит до бюджета r-file-size без изменения формата событий; запись известного долга удалена."
    ),
);
