use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-level-compiled",
    title: NonEmptyStr::new("Уровень входит в скомпилированный реестр"),
    slice: crate::slice::s_level_compiled,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_002),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "plan::scan_plan сканирует doc/level/ наравне с прочими реестрами: порождаются модули записей level!, константы-ссылки LevelRef и список ALL_LEVELS, имя файла сверяется с slug-идентификатором компилятором."
    ),
);
