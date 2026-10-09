use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-emit-rules",
    title: NonEmptyStr::new("Проекции правил и исключений из реестра"),
    slice: crate::slice::s_rules_entry,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_060),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "cargo dacc emit rules пишет файл правил в корне рабочего пространства и dacc.allow в корне каждого крейта с долгом из записей rule!; повторный запуск идентичен закоммиченному; --check отказывает на устаревшей проекции; тест на правку записи долга одного крейта."
    ),
);
