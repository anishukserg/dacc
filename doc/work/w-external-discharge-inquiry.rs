use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::{InquiryOutcome, WorkOrigin};
use std::num::NonZeroU16;

dacc_work::work!("w-external-discharge-inquiry",
    title: NonEmptyStr::new("Внешнее погашение записи baseline"),
    slice: crate::slice::s_compile_time_checks,
    origin: WorkOrigin::Inquiry { question: NonEmptyStr::new("Как погашение записи baseline ссылается на реестр долга продукта, чтобы у продукта не было двух реестров долга (материал — doc/slice/s-compile-time-checks.md, §5 И4)?"), produces: InquiryOutcome::Adr, timebox_days: NonZeroU16::new(3).unwrap() },
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Решение вводит типизированную внешнюю ссылку погашения и называет, кто проверяет её разрешимость."),
);
