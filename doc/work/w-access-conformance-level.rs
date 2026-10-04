use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-access-conformance-level",
    title: NonEmptyStr::new("conformance: уровень L0–L4 объявлением"),
    slice: crate::slice::s_access_owner_gates,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_003),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "conformance читает записи level! (подсистема → L0–L4) и отвечает уровнем поверх счётчиков решений и работ; подсистема без записи — уровень не объявлен, а не угадан."
    ),
);
