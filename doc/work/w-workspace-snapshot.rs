use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-workspace-snapshot",
    title: NonEmptyStr::new("Снимок рабочего пространства и проверка его свежести"),
    slice: crate::slice::s_workspace_snapshot,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_056),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "cargo dacc emit workspace пишет doc/workspace.tsv по cargo metadata; повторный запуск идентичен закоммиченному; emit workspace --check — шаг калитки; скан порождает константы членов; тест доказывает отказ на устаревшем снимке."
    ),
);
