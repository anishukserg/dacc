use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-scope-glob-empty",
    title: NonEmptyStr::new("Шаблон области без единого файла — отказ"),
    slice: crate::slice::s_pilot_angarabase,
    origin: WorkOrigin::Request(crate::intake::i_pilot_scope_glob_empty),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Калитка отказывает правилу, у которого отдельный шаблон области (меры или охвата) или тестовых путей не выбирает ни одного файла ни в одном члене, и называет шаблон; исключение, которое ничего не исключает, — тот же отказ; тест."),
);
