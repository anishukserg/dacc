use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-registry-one-include",
    title: NonEmptyStr::new("Реестр подключает порождённое одной строкой"),
    slice: crate::slice::s_release_compat,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_076),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("emit_registry пишет один файл, который подключает всё порождённое, и реестр обходится одной строкой include; прежний список include в lib.rs продолжает работать. Реестр с единственной зависимостью от фасада dacc и chrono собирается, и тест это держит. Новый порождаемый файл не требует правки lib.rs проекта."),
);
