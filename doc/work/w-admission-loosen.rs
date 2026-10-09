use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-admission-loosen",
    title: NonEmptyStr::new("Расширение прав профиля — ослабление храповика"),
    slice: crate::slice::s_l4_independence,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_admission_self_grant,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Вычисление ослабления считает ручкой любое право записи admission!, ставшее true, и новый профиль с правом; тест: агент, выдавший себе loosen, отвергается без трейлера и не приземляет без права."
    ),
);
