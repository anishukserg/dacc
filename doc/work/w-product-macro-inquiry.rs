use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::{InquiryOutcome, WorkOrigin};
use std::num::NonZeroU16;

dacc_work::work!("w-product-macro-inquiry",
    title: NonEmptyStr::new("Вход rule! в продуктовые крейты — процедурный макрос"),
    slice: crate::slice::s_compile_time_checks,
    origin: WorkOrigin::Inquiry { question: NonEmptyStr::new("Проверяет ли rule! продуктовые крейты при их собственной компиляции процедурным макросом с общим кодом вердикта и калиткой-отчётом, а не сканом в build.rs реестра, и как калитка обходит окно устаревшего вердикта cargo (материал — doc/slice/s-compile-time-checks.md, §3, §4, §5 И2)?"), produces: InquiryOutcome::Adr, timebox_days: NonZeroU16::new(3).unwrap() },
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Решение уточняет решение 56: вход rule! в продуктовые крейты, общий код вердикта у макроса и калитки, список исключений на крейт, безусловный скан калитки, только ошибки без cargo::warning."),
);
