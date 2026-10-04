use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-access-invariants",
    title: NonEmptyStr::new("Инварианты RFC-0003: потолки, усечение, законный отказ"),
    slice: crate::slice::s_contract_invariants,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_003),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Четыре инварианта RFC-0003 — потолок map 8 КБ, потолок state 2 КБ, явное усечение, поле legitimate — имеют записи invariant! со статусом Enforced: исполнение названо живыми якорями на механизме, обход опробован атакующими тестами."
    ),
);
