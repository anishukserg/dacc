use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-lints-fix-cli",
    title: NonEmptyStr::new("Исправление мест линтов в dacc-cli"),
    slice: crate::slice::s_1_2_0_lints,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Места линтов стандарта в dacc-cli исправлены, остаток от 1273 мест замера v2 после w-lints-fix-libs; clippy с новыми линтами чист по всему рабочему пространству, кроме LINT-DEBT; публичный API не изменился"),
);
