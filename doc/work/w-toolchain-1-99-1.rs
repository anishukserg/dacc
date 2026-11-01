use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-toolchain-1-99-1",
    title: NonEmptyStr::new("Переход тулчейна и минимальной версии на 1.99.1"),
    slice: crate::slice::s_toolchain_1_99_1,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_058),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("rust-toolchain.toml — 1.99.1, rust-version — 1.99.1; проект-проба тестов полного яруса объявляет 1.99.1, и ни один тест dacc-cli не требует тулчейна 1.83.0; полный ярус калитки зелёный на 1.99.1 с тем же числом атак; upgrade! u-1-1-0-msrv-1-99-1 и требование в DACC.md обновлены."),
);
