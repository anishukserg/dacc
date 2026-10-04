use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-access-conformance",
    title: NonEmptyStr::new("conformance: уровень подсистем из реестра"),
    slice: crate::slice::s_access_goal,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_003),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "conformance отвечает из реестра: по каждой подсистеме таксономии число решений, инвариантов и работ; формальный уровень L0–L4 остаётся отдельным механизмом объявления."
    ),
);
