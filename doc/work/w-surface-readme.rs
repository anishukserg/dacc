use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-surface-readme",
    title: NonEmptyStr::new("Корневой README — английский без жаргона"),
    slice: crate::slice::s_public_surface_github_english,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_049),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "Корневой README.md на английском без внутреннего жаргона; команды и коды отказа не переименованы."
    ),
);
