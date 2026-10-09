use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-subject-axis",
    title: NonEmptyStr::new("Предмет у гарантий, шагов калитки и в survey"),
    slice: crate::slice::s_subject_axis,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_059),
    taxon: taxon!(Subsystem, Access),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Столбец предмета в GUARANTEES.md; поле subject у каждого шага калитки в машинном контракте; survey выводит число правил rule! по предмету и правила о форме, исполняемые вне компилятора; тест на контракт."
    ),
);
