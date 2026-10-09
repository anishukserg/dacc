use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-survey-emit-flag",
    title: NonEmptyStr::new("survey принимает --emit <путь>"),
    slice: crate::slice::s_docs_truth,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_003,
        limitation: crate::limitation::l_survey_emit_flag,
    },
    taxon: taxon!(Subsystem, Access),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "survey --emit <путь> записывает отчёт в файл и печатает SURVEY <путь>; позиционная форма сохранена; --emit без значения — отказ с кодом; тест на запись."
    ),
);
