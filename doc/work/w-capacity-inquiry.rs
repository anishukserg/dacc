use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::{InquiryOutcome, WorkOrigin};
use std::num::NonZeroU16;

dacc_work::work!("w-capacity-inquiry",
    title: NonEmptyStr::new("Как вычисляется проверочная ёмкость"),
    slice: crate::slice::s_hypothesis_prototypes,
    origin: WorkOrigin::Inquiry { question: NonEmptyStr::new("Как вычисляется проверочная ёмкость: кто объявляет ёмкость, как из неё выводится лимит незавершённой работы и чем проверяется его действие?"), produces: InquiryOutcome::Adr, timebox_days: NonZeroU16::new(3).unwrap() },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Решение объявляет расчёт лимита незавершённой работы от ёмкости: кто объявляет ёмкость, как выводится лимит и какой критерий провала у гипотезы H2"),
);
