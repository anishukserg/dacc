use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-generated-assert-line",
    title: NonEmptyStr::new("Порождённое утверждение не попадает в комментарий"),
    slice: crate::slice::s_registry_integrity,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_001,
        limitation: crate::limitation::l_commented_assertion,
    },
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Перевод строки в журнальном модуле скана исправлен; тест требует, чтобы каждое порождённое const-утверждение стояло вне комментария; проверка обязательств исполняется из журнального модуля."
    ),
);
