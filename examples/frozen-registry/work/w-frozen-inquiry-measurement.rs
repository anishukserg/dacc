use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::{InquiryOutcome, WorkOrigin};
use std::num::NonZeroU16;

dacc_work::work!("w-frozen-inquiry-measurement",
    title: NonEmptyStr::new("Снять неопределённость: измерение"),
    slice: crate::slice::s_frozen_open,
    origin: WorkOrigin::Inquiry {
        question: NonEmptyStr::new("Какой вариант выбрать?"),
        produces: InquiryOutcome::Measurement,
        timebox_days: NonZeroU16::new(3).unwrap(),
    },
    taxon: taxon!(Subsystem, Core),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Вопрос снят."),
);
