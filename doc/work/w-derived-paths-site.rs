use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-derived-paths-site",
    title: NonEmptyStr::new("Сайт — порождённый путь DACC"),
    slice: crate::slice::s_release_1_0_0,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_066),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("dacc.toml DACC задаёт derived_paths = \"site/src\": перепорождённый коммитом сайт не обесценивает проверку, привязанную к дереву; ослабление приземляет сопровождающий."),
);
