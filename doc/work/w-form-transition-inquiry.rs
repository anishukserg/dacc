use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::{InquiryOutcome, WorkOrigin};
use std::num::NonZeroU16;

dacc_work::work!("w-form-transition-inquiry",
    title: NonEmptyStr::new("Ось «форма / поведение / переход» в шкале силы гарантий"),
    slice: crate::slice::s_compile_time_checks,
    origin: WorkOrigin::Inquiry { question: NonEmptyStr::new("Как ось «что судит правило — форму состояния, поведение или переход» встраивается в шкалу силы гарантий, в survey и в метрику налога скриптов (материал — doc/slice/s-compile-time-checks.md, §1, §2, §5 И1)?"), produces: InquiryOutcome::Adr, timebox_days: NonZeroU16::new(3).unwrap() },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Решение вводит ось «форма / поведение / переход»: куда обязано стремиться правило каждого вида, как survey классифицирует проверки продукта и как считается налог скриптов."),
);
