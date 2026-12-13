use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-release-date-1-1-0",
    title: NonEmptyStr::new("Дата выпуска 1.1.0 в CHANGELOG: 2026-12-14"),
    slice: crate::slice::s_1_1_0_release_final,
    origin: WorkOrigin::Toil { justification: NonEmptyStr::new("правило проверки выпуска: дата раздела CHANGELOG — дата выпуска; владелец публикует 1.1.0 2026-12-14") },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("раздел CHANGELOG 1.1.0 датирован днём публикации 2026-12-14; tools/release/check — все шаги ok на коммите выпуска при чистом дереве"),
);
