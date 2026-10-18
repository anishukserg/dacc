use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-crate-root-attacks",
    title: NonEmptyStr::new("Атака в корне крейта входит в счёт"),
    slice: crate::slice::s_gate_robustness,
    origin: WorkOrigin::Request(crate::intake::i_crate_root_attacks),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("compile_fail doctest корня крейта (строка лога без имени элемента) считается атакой и входит в точный пол; тест разборщика на такую строку."),
);
