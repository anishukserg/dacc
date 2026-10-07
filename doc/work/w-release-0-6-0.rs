use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-release-0-6-0",
    title: NonEmptyStr::new("Выпуск 0.6.0: версия, тег v0.6.0, публикация"),
    slice: crate::slice::s_release_0_6_0,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_030),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Версия рабочего пространства поднята до 0.6.0 вместе с версиями path-зависимостей; тег v0.6.0 поставлен на коммит с ней; публикуемые крейты опубликованы 0.6.0 на crates.io в порядке зависимостей; cargo search показывает 0.6.0."
    ),
);