use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-inquiry-no-code",
    title: NonEmptyStr::new("Коммит исследования не меняет код"),
    slice: crate::slice::s_honest_proofs,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_inquiry_lands_code,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "cargo dacc commit и msg-check отказывают коммиту, все трайлеры Dacc-Work которого называют работы Inquiry, если он меняет пути вне каталога реестра; код отказа стабилен; тест на отказ и позитивный контроль."
    ),
);
