use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-land-atomic-discharge",
    title: NonEmptyStr::new("Приземление работы, погашающей обязательство, фиксирует погашение в том же коммите"),
    slice: crate::slice::s_obligation_reconciliation,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_slice_obligation_ignored,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "work land, приземляя работу, которая по предикату погашает обязательство, требует зафиксировать погашение записи в том же коммите — приземление исполнителя с оставленным открытым «долгом» не проходит сверку; калитка на дереве приземления прогоняет двустороннюю сверку обязательств."
    ),
);