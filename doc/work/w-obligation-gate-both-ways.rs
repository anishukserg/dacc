use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-obligation-gate-both-ways",
    title: NonEmptyStr::new("Калитка сверяет обязательства с исполнителями норм в обе стороны"),
    slice: crate::slice::s_obligation_reconciliation,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_slice_obligation_ignored,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Шаг калитки вычисляет для каждого ADR/RFC, есть ли у связывающего обещания исполнитель, сверяет с записями obligation/ и отказывает кодом при расхождении в обе стороны — «записано открытым, исполнитель появился» и «норма без исполнителя не записана»; обратная сверка опирается на явный маркер нормы у ADR/RFC."
    ),
);