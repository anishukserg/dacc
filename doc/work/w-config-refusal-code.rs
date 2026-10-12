use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-config-refusal-code",
    title: NonEmptyStr::new("Отказ настройки — свой код и исправление"),
    slice: crate::slice::s_pilot_transition,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_003, violated: NonEmptyStr::new("Каждый отказ несёт причину и исправление, ведущее к цели (решение 64).") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Неизвестный или переименованный ключ dacc.toml отвергается кодом config-key, а не repo-not-discovered; строка fix: называет новый ключ при переименовании (wip_limit → verification_capacity); тест."),
);
