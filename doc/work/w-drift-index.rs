use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-drift-index",
    title: NonEmptyStr::new("Drift-индекс как управляющая метрика"),
    slice: crate::slice::s_hypothesis_prototypes,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_052),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("cargo dacc metrics печатает drift-индекс — число осиротевших якорей тем же счётчиком, что и cargo dacc drift; сценарий показывает рост индекса на введённом дрейфе и возврат к нулю после устранения"),
);
