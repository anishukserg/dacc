use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::{InquiryOutcome, WorkOrigin};
use std::num::NonZeroU16;

dacc_work::work!("w-debt-ledger-inquiry",
    title: NonEmptyStr::new("Ledger долга: предел и условие погашения"),
    slice: crate::slice::s_hypothesis_prototypes,
    origin: WorkOrigin::Inquiry { question: NonEmptyStr::new("Что ведёт ledger долга — ограничения, обязательства или baseline, какой предел он держит и какое условие погашения обязательно?"), produces: InquiryOutcome::Adr, timebox_days: NonZeroU16::new(3).unwrap() },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Решение называет носитель ledger'а долга — ограничения, обязательства или baseline, его предел и обязательное условие погашения, с критерием провала гипотезы H4"),
);
