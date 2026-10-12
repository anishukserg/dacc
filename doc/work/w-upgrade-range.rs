use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-upgrade-range",
    title: NonEmptyStr::new("upgrade печатает все шаги диапазона выпусков"),
    slice: crate::slice::s_pilot_transition,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_003, violated: NonEmptyStr::new("cargo dacc upgrade <from> <to> печатает полный список шагов перехода (решение 44).") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("cargo dacc upgrade <from> <to> печатает все записи upgrade! между выпусками по порядку, а не только точное совпадение from и to; upgrade 0.5.2 0.7.0 печатает шаги 0.6.0 и 0.7.0; тест."),
);
