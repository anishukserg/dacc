use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-sweep-doc-fix",
    title: NonEmptyStr::new("Верная семантика cargo-sweep в CONTRIBUTING.md"),
    slice: crate::slice::s_sweep_doc_fix,
    origin: WorkOrigin::Toil { justification: NonEmptyStr::new("Запись в CONTRIBUTING.md утверждала, что cargo sweep --time 0 опустошает target/, но флаг удаляет только артефакты старше N дней: --time 0 ничего не удаляет. Полное опустошение — cargo clean.") },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("CONTRIBUTING.md объясняет, что cargo sweep --time N удаляет только старше N дней, а полное опустошение target/ делает cargo clean."),
);
