use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-work-invariants",
    title: NonEmptyStr::new("Инварианты RFC-0002: уборка, исследование, дерево, журнал"),
    slice: crate::slice::s_contract_invariants,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_002),
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Четыре инварианта RFC-0002 сверх i-work-origin — уборка по замещённому, исследование без приземления кода, доказательство на хэше дерева, неизменность событий журнала — имеют записи invariant! с живыми якорями и статусом Enforced."
    ),
);
