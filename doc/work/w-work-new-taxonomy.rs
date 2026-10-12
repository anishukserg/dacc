use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-work-new-taxonomy",
    title: NonEmptyStr::new("work new принимает таксоны проекта"),
    slice: crate::slice::s_pilot_transition,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("Генератор работы годится любому проекту на DACC, а не только самому DACC.") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("work new --taxon принимает подсистемы из таксономии проекта (doc/taxonomy.rs), а не только DACC; неизвестный таксон — отказ со списком допустимых; тест на фикстуре с чужой таксономией."),
);
