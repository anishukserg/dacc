use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-access-board",
    title: NonEmptyStr::new("board: что в работе прямо сейчас"),
    slice: crate::slice::s_access_goal,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_003),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "board отвечает из реестра: открытые срезы и начатые работы с их состоянием и срезом; без начатой работы — отдельный ответ, а не пустой успех."
    ),
);
