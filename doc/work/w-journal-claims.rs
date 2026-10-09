use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-journal-claims",
    title: NonEmptyStr::new("Захват работы ссылкой в общем каталоге git"),
    slice: crate::slice::s_journal_concurrency,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_journal_double_admission,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "work next и work land создают refs/dacc/claims/<работа> атомарно через git update-ref с пустым ожидаемым значением; работа, захваченная другой копией, не выдаётся и не приземляется с кодом отказа; тест на двух связанных рабочих копиях."
    ),
);
