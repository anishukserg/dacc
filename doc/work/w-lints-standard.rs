use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-lints-standard",
    title: NonEmptyStr::new("Линты по стандарту портфеля: clippy.toml и workspace.lints, LINT-DEBT с храповиком"),
    slice: crate::slice::s_1_2_0_lints,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("clippy.toml и [workspace.lints] следуют harness/rust-lints.md, включая clippy::cargo на уровне warn; линты без исполнения записаны как LINT-DEBT (замер v2: 38 пар, 4094 места) с храповиком, долг только убывает; allow на is_empty заменён на expect; из 5367 мест замера (82 линта) остаётся исправить 1273"),
);
