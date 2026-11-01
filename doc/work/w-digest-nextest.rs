use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-digest-nextest",
    title: NonEmptyStr::new("Digest читает short-формат и nextest, раннер получает глагол nextest"),
    slice: crate::slice::s_agent_run,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_073),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("cargo dacc digest называет код, файл и строку каждой ошибки журнала с --message-format=short, а на выводе cargo nextest — упавшие тесты с паникой и счётчик прошедших; digest ничего не утверждает о прошедших, когда журнал их не называет, вместо печати passed 0; cargo dacc run получает глагол nextest, если cargo-nextest установлен, и называет его отсутствие отказом."),
);
