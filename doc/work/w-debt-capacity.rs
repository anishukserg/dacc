use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-debt-capacity",
    title: NonEmptyStr::new("Ёмкость долга debt_capacity"),
    slice: crate::slice::s_l3_levels,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_065),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Ключ debt_capacity в dacc.toml; калитка отказывает, если записей known во всех rule! больше; рост ёмкости — ручка ослабления; тест."
    ),
);
