use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-survey-bus-factor",
    title: NonEmptyStr::new("survey считает bus-factor проекта"),
    slice: crate::slice::s_survey_bus_factor,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_003),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "cargo dacc survey включает bus-factor: концентрация вкладов по авторам git-истории названа числом и именами, недоступность git отвечает честным отказом, а не нулём."
    ),
);
