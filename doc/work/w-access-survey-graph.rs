use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-access-survey-graph",
    title: NonEmptyStr::new("survey: граф зависимостей крейтов"),
    slice: crate::slice::s_access_owner_gates,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_003),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "survey разворачивает граф зависимостей крейтов из Cargo.toml — кто от кого зависит — поверх прежних счётчиков; зависимость без файла — отдельный отказ, а не пустой граф."
    ),
);
