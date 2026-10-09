use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-rules-step",
    title: NonEmptyStr::new("Шаг калитки rules: безусловный скан и присутствие макроса"),
    slice: crate::slice::s_rules_entry,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_060),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Шаг калитки rules вызывает dacc-rules по всем членам рабочего пространства без сборки, перечисляет все нарушения, отказывает на члене без check_crate!() и на устаревших проекциях; тест на перезапись файла на месте со старым временем изменения — калитка красная."
    ),
);
