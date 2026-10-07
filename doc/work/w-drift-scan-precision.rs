use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-drift-scan-precision",
    title: NonEmptyStr::new("Drift-индекс не считает тестовые фикстуры за дрейф"),
    slice: crate::slice::s_supervision_findings,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_003,
        limitation: crate::limitation::l_drift_counts_test_fixtures,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Сбор якорей drift-индекса сканирует только crates/ и пропускает тестовые файлы *_tests.rs, поэтому якоря-фикстуры скана и демо-пример не считаются дрейфом; индекс показывает только реальные осиротевшие якоря кода DACC."
    ),
);