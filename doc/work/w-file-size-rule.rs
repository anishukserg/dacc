use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-file-size-rule",
    title: NonEmptyStr::new("Бюджет размера файла DACC — правило реестра"),
    slice: crate::slice::s_structural_rules,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_056),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Внутренний тест file_size.rs заменён записью rule! с тем же бюджетом и baseline; правило наследования линтов охватывает все члены, включая реестровый крейт."
    ),
);
