use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::{InquiryOutcome, WorkOrigin};
use std::num::NonZeroU16;

dacc_work::work!("w-gate-boundary-inquiry",
    title: NonEmptyStr::new("Граница прав калитки"),
    slice: crate::slice::s_compile_time_checks,
    origin: WorkOrigin::Inquiry { question: NonEmptyStr::new("Как калитка собирается не из проверяемого дерева и как ослабление baseline или исключений вычисляется сравнением «до/после» и принимается только с подписью владельца (материал — doc/slice/s-compile-time-checks.md, §4, §5 И3)?"), produces: InquiryOutcome::Adr, timebox_days: NonZeroU16::new(3).unwrap() },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Решение называет источник калитки, правило направления изменения baseline и форму подписи владельца на ослабление."),
);
