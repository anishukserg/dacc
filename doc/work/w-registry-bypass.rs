use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-registry-bypass",
    title: NonEmptyStr::new("Ссылку создаёт только скан"),
    slice: crate::slice::s_registry_integrity,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_001,
        limitation: crate::limitation::l_registry_bypass,
    },
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Проверка обхода охватывает каждый непорождённый файл реестрового крейта; include! и #[path] в файлах записей — ошибка скана; тест на каждый путь обхода."
    ),
);
