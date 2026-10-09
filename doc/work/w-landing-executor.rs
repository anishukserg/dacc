use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-landing-executor",
    title: NonEmptyStr::new("Журнал называет, кто приземлил работу"),
    slice: crate::slice::s_l4_independence,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("Журнал — аудит того, кто что сделал, включая агентов (тезис 4 DACC.md): событие приземления называет профиль исполнителя.") },
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("События gate и landed несут профиль исполнителя (поле executor), work land и work done его пишут, свёртка и метрики его читают; работа без названного исполнителя в новом событии не приземляется; тест."),
);
