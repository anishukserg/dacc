use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::{InquiryOutcome, WorkOrigin};
use std::num::NonZeroU16;

dacc_work::work!("w-tax-inventory",
    title: NonEmptyStr::new("Инвентаризация восьми налогов пилота nerpa"),
    slice: crate::slice::s_tax_inventory,
    origin: WorkOrigin::Inquiry {
        question: NonEmptyStr::new(
            "Какие из восьми налогов пилота nerpa снижены механизмом, а какие остаются налогом?"
        ),
        produces: InquiryOutcome::Measurement,
        timebox_days: NonZeroU16::new(2).unwrap(),
    },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "Запись чтения фиксирует восемь налогов пилота против механизмов DACC: по каждому назван механизм и статус — снижен, частично снижен или не снижен."
    ),
);
