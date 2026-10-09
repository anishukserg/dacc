use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-attack-precision",
    title: NonEmptyStr::new("Каждая атака отказывает по названной причине"),
    slice: crate::slice::s_honest_proofs,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_001,
        limitation: crate::limitation::l_vacuous_attacks,
    },
    taxon: taxon!(Subsystem, Knowledge),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Атаки dacc-derive проверяют текст ошибки; атака на пустое значение доказывает невыразимость пустоты; атака на стандартную библиотеку заменена атакой на механизм DACC; пол атак DACC равен их числу, и калитка отказывает при расхождении."
    ),
);
