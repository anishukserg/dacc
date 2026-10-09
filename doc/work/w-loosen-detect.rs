use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-loosen-detect",
    title: NonEmptyStr::new("Вычисление ослабления храповика по паре коммитов"),
    slice: crate::slice::s_loosening,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_061),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Хук commit-msg и msg-check сравнивают коммит с родителем по ручкам храповика — записи долга, пределы правил, вызов макроса, освобождение component!, пол атак — и отказывают кодом loosening-unstated без трейлера Dacc-Loosen; ужесточение проходит; тест на каждую ручку."
    ),
);
