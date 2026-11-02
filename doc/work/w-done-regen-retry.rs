use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-done-regen-retry",
    title: NonEmptyStr::new("Повтор work done после подъёма пола не теряет перепорождённое"),
    slice: crate::slice::s_project_start,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("cargo dacc work done сам перепорождает порождённое и включает его в коммит (ADR-2026-063) и сам поднимает пол атак; когда нужно и то и другое, повторная попытка не видит файлов, перепорождённых первой, они выпадают из дерева будущего коммита, и посадка отказывает changelog-stale.") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Посадка cargo dacc work done, которой нужны и перепорождённый файл, и подъём пола атак, проходит с первого вызова без перечисления порождённых файлов в путях; файлы первой попытки входят в коммит, а тест держит это на дереве с устаревшим CHANGELOG и новой атакой. Совет при устаревшем порождённом файле называет и его включение в пути коммита: повторный вызов после отказа без этого не проходит."),
);
