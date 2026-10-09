use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-hook-verdict-prose",
    title: NonEmptyStr::new("Проза вердикта хука по JSON отказа"),
    slice: crate::slice::s_gate_and_ci,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_hook_false_ok,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "Строка {\"ok\":false,...} внешней калитки печатается хуком как GATE FAIL с шагом и кодом отказа; тест с поддельной внешней калиткой в дереве фикстуры требует GATE FAIL и отсутствие GATE OK."
    ),
);
