use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::{InquiryOutcome, WorkOrigin};
use std::num::NonZeroU16;

dacc_work::work!("w-hypotheses-criteria",
    title: NonEmptyStr::new("Критерии провала пяти гипотез записаны решением"),
    slice: crate::slice::s_hypothesis_criteria,
    origin: WorkOrigin::Inquiry { question: NonEmptyStr::new("Какие метрика, порог и критерий провала объявляет каждая из пяти гипотез DACC до проверки, и кто выносит вердикт?"), produces: InquiryOutcome::Adr, timebox_days: NonZeroU16::new(2).unwrap() },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Решение adr-2026-052 объявляет пять гипотез с метрикой, порогом и критерием провала каждая; DACC.md и GUARANTEES.md ссылаются на него"),
);
