use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-lints-fix-libs",
    title: NonEmptyStr::new("Исправление мест линтов в библиотечных крейтах"),
    slice: crate::slice::s_1_2_0_lints,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Места линтов стандарта в библиотечных крейтах (все, кроме dacc-cli) исправлены из 1273 мест замера v2 (доля, не отнесённая к dacc-cli); clippy с новыми линтами чист в этих крейтах; публичный API не изменился, semver-checks чистый"),
);
