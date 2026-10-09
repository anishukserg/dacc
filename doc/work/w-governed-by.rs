use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-governed-by",
    title: NonEmptyStr::new("Маркер governed_by: код называет решение"),
    slice: crate::slice::s_code_to_doc,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_056),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Атрибут в dacc-derive называет решение строкой; скан реестра сверяет её с реестром — несуществующее или заменённое решение даёт ошибку сборки с файлом и строкой; refs показывает обратные ссылки."
    ),
);
