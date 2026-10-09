use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-journal-union-merge",
    title: NonEmptyStr::new("Слияние журнала стратегией union"),
    slice: crate::slice::s_journal_concurrency,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_journal_merge_conflict,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        ".gitattributes объявляет journal.toml со стратегией merge=union; тест сливает две ветки с дописанным журналом без конфликта, и калитка принимает результат как дописывание."
    ),
);
