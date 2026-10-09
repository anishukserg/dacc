use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-coverage-badge",
    title: NonEmptyStr::new("Своя плашка покрытия вместо codecov"),
    slice: crate::slice::s_coverage_badge,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_archived_coverage_uploader,
    },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "coverage.yml считает процент строк cargo llvm-cov и публикует JSON для shields.io на ветку coverage-badge отдельной работой с правом записи; README читает плашку оттуда; тест политики CI отвергает загрузчик codecov и секрет CODECOV_TOKEN."
    ),
);
