use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-dacc-level-l4",
    title: NonEmptyStr::new("DACC объявляет L4 своих подсистем"),
    slice: crate::slice::s_release_1_0_0,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_065),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("dacc.toml DACC задаёт debt_capacity и явную verification_capacity; записи level! всех подсистем DACC объявляют L4; шаг levels калитки зелёный, conformance отмечает каждое требование; невыполненное требование названо, а не обойдено."),
);
