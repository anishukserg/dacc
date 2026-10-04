use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-where-owner-gates",
    title: NonEmptyStr::new("where: владелец и обязательные гейты"),
    slice: crate::slice::s_access_owner_gates,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_003),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "where --file называет владельца — авторов решений, регулирующих место, — и обязательные гейты места; рендер покрыт тестами."
    ),
);
