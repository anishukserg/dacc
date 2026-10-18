use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-release-1-0-0",
    title: NonEmptyStr::new("Версия 1.0.0 и тег v1.0.0"),
    slice: crate::slice::s_release_1_0_0,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_030),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Версия рабочего пространства и path-зависимостей — 1.0.0; version::NEXT_RELEASE и закрепления в тестах — 1.0.0; записи u-0-7-0-* названы и помечены 0.6.0 → 1.0.0, заголовок руководства и CHANGELOG — 1.0.0; калитка полного яруса зелёная; тег v1.0.0 на коммите выпуска."),
);
