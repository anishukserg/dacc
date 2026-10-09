use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rule-record",
    title: NonEmptyStr::new("Запись rule! с мерой, baseline и типизированным погашением"),
    slice: crate::slice::s_structural_rules,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_056),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Схема rule! с обязательной мерой (размер файла, запрет mod.rs, наследование линтов); baseline с погашением — ссылкой на работу; запись, гасимая брошенной работой или работой закрытого среза, не собирается; скан меряет с кэшем по файлам в OUT_DIR."
    ),
);
