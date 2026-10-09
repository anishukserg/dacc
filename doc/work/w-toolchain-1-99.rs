use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-toolchain-1-99",
    title: NonEmptyStr::new("Переход тулчейна и минимальной версии на 1.99"),
    slice: crate::slice::s_toolchain_1_99,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_058),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "rust-toolchain.toml — 1.99.0, rust-version — 1.99; полный ярус калитки зелёный на 1.99.0; upgrade! u-0-7-0-msrv-1-99 и требование в DACC.md обновлены."
    ),
);
