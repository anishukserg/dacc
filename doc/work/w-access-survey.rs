use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-access-survey",
    title: NonEmptyStr::new("survey: обследование проекта"),
    slice: crate::slice::s_access_goal,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_003),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "survey --emit <path> пишет обследование проекта — крейты, исходники, якоря, решения, спецификации, работы и ограничения — и ничего не меняет; без --emit печатает сводку."
    ),
);
