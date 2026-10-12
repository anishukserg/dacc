use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-derived-indexing",
    title: NonEmptyStr::new("Порождённый derived.rs без индексации"),
    slice: crate::slice::s_pilot_transition,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_001, violated: NonEmptyStr::new("Порождённый код реестра собирается в проекте потребителя без исключений lint-ов.") },
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Код, порождаемый сканом, не нарушает clippy::indexing_slicing и прочие строгие lint-ы потребителя; тест компилирует порождённое с deny(clippy::indexing_slicing)."),
);
