use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-discharge-predicate",
    title: NonEmptyStr::new("Условие погашения обязательства — типизированный предикат, а не свободный текст"),
    slice: crate::slice::s_obligation_reconciliation,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_obligation_criteria,
    },
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Obligation несёт типизированное условие погашения Discharge: Obligation(self) или Norm(AdrRef | RfcRef); обязательство погашается приземлённой работой с происхождением Decision(source), Specification(source) или Obligation(self), а не только Obligation; свободный текст discharged_when заменён предикатом, который вычисляет свёртка журнала."
    ),
);