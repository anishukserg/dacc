use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-capacity-upgrade",
    title: NonEmptyStr::new("Переименование wip_limit с шагом миграции"),
    slice: crate::slice::s_gate_and_ci,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_capacity_rename_silent,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Ключ wip_limit отвергается отказом, называющим verification_capacity; шаг upgrade! к 0.7.0; CHANGELOG.md описывает замену; тест на отказ."
    ),
);
