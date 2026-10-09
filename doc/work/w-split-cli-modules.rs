use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-split-cli-modules",
    title: NonEmptyStr::new("Разбиение крупных модулей dacc-cli"),
    slice: crate::slice::s_file_budget,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_040),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "gate.rs, work.rs, message.rs, hooks.rs и tests/work_commands.rs разбиты по обязанностям до бюджета r-file-size без изменения поведения; их записи известного долга удалены."
    ),
);
