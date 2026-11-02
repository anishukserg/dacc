use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-frozen-defect",
    title: NonEmptyStr::new("Починка дефекта"),
    slice: crate::slice::s_frozen_done,
    origin: WorkOrigin::Defect {
        specification: crate::rfc::rfc_2026_001,
        violated: NonEmptyStr::new("Запись не собралась после выпуска."),
    },
    taxon: taxon!(Subsystem, Docs),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Дефект исправлен, красный тест до починки назван."),
);
