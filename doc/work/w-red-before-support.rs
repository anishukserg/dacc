use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-red-before-support",
    title: NonEmptyStr::new("RedBefore не накладывает починку тестовой опоры"),
    slice: crate::slice::s_honest_proofs,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_red_before_support_overlay,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "На родителя накладываются добавленные коммитом тестовые файлы и изменённые тестовые файлы с тестами; изменённый вспомогательный модуль без тестов не накладывается; тест доказывает, что починка в тестовой опоре приземляется с красным тестом."
    ),
);
