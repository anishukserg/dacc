use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-release-1-2-0",
    title: NonEmptyStr::new("Выпуск 1.2.0"),
    slice: crate::slice::s_release_1_2_0,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_030),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Раздел CHANGELOG 1.2.0 датирован днём выпуска; tools/release/check — все шаги ok на коммите выпуска при чистом дереве; полный ярус калитки зелёный; тег v1.2.0 стоит на коммите выпуска. Публикацию и push делает сопровождающий."),
);
