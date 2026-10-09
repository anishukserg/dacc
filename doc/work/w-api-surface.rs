use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-api-surface",
    title: NonEmptyStr::new("Полная публичная поверхность без мёртвых ссылок"),
    slice: crate::slice::s_docs_truth,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_001,
        limitation: crate::limitation::l_api_surface,
    },
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Фасад dacc реэкспортирует всю схему и макросы; ScanError реализует std::error::Error, помечен non_exhaustive и несёт строку и столбец ошибки разбора; BreakingRef и GateRef порождаются или удалены; шаг upgrade! для удалённого."
    ),
);
