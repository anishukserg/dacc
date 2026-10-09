use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-publish-set",
    title: NonEmptyStr::new("Набор публикации включает dacc-rules и dacc-rules-macro"),
    slice: crate::slice::s_pilot_adoption,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_034),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Порядок публикации крейтов включает dacc-rules и dacc-rules-macro; cargo publish --dry-run проходит для каждого крейта в порядке зависимостей; тест или шаг калитки сверяет набор публикации с членами рабочего пространства."
    ),
);
