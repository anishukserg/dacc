use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-directives-in-gate",
    title: NonEmptyStr::new("Калитка проверяет свежесть файлов-директив"),
    slice: crate::slice::s_gate_and_ci,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_003,
        limitation: crate::limitation::l_directives_unchecked,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Шаг калитки исполняет emit all --check; AGENTS.md перегенерирован; тест доказывает отказ калитки на устаревшем файле-директиве."
    ),
);
