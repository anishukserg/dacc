use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-intake-outcomes",
    title: NonEmptyStr::new("Исходы заявки Answered и Noted"),
    slice: crate::slice::s_intake_followups,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_069),
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("IntakeOutcome::Answered { by } (решение, спецификация, инвариант) и Noted { reason } только для Observation — ошибка компиляции иначе; сверка и калитка срока знают исходы; атаки и контроли; шаг upgrade!."),
);
