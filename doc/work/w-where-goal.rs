use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-where-goal",
    title: NonEmptyStr::new("where: подсистема, решения с запретами, инварианты"),
    slice: crate::slice::s_access_goal,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_003),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "where --file отвечает подсистемой из решений, решениями с их полем constraints и инвариантами по enforced_by поверх прежних якорей, документов и работ; рендер и разбор покрыты тестами."
    ),
);
