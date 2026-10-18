use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-attack-count-flake",
    title: NonEmptyStr::new("Число атак калитки детерминировано"),
    slice: crate::slice::s_gate_robustness,
    origin: WorkOrigin::Request(crate::intake::i_attack_count_flake),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Причина скачка 64/60 найдена и устранена либо названа; повторные прогоны калитки дают одно число; тест или проба повторяемости."),
);
