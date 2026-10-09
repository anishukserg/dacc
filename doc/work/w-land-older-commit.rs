use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-land-older-commit",
    title: NonEmptyStr::new("Приземление более раннего коммита работы"),
    slice: crate::slice::s_cli_hygiene,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_land_older_commit,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Калитка принимает --base <ревизия> — опору сверки дописывания журнала, по умолчанию HEAD; work land передаёт родителя приземляемого коммита; тест приземляет коммит работы после того, как журнал дописан другой работой."
    ),
);
