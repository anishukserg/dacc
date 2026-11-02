use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-ls-status-value",
    title: NonEmptyStr::new("cargo dacc ls называет статус записи именем варианта"),
    slice: crate::slice::s_release_compat,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_003, violated: NonEmptyStr::new("cargo dacc ls перечисляет записи вида с их статусами; у решения SupersededBy(crate::adr::x) вместо статуса печатается обломок пути x), а у инварианта с многострочным статусом Enforced или Claimed строка ломается и содержит обломок значения.") },
    taxon: taxon!(Subsystem, Access),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("cargo dacc ls adr и ls invariant печатают у каждой записи имя варианта статуса одной строкой, --status отбирает по этому имени, а тест держит это на записях замороженного образца всех вариантов."),
);
