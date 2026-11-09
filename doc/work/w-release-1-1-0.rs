use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-release-1-1-0",
    title: NonEmptyStr::new("Выпуск 1.1.0"),
    slice: crate::slice::s_release_1_1_0,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_076),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("CHANGELOG называет 1.1.0 с датой, руководство перехода doc/upgrade/GUIDE.md написано по пробному переводу пилота B, калитка полного яруса зелёная, тег v1.1.0 стоит на коммите выпуска. Публикацию и push делает сопровождающий."),
);
