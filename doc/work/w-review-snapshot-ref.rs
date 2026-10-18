use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-review-snapshot-ref",
    title: NonEmptyStr::new("Проверенный коммит держится ссылкой"),
    slice: crate::slice::s_gate_robustness,
    origin: WorkOrigin::Request(crate::intake::i_review_snapshot_ref),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Команда фиксирует снимок для проверки под refs/dacc/reviewed/<w> и печатает sha; сборка мусора его не удаляет; ссылка снимается при приземлении; тест."),
);
