use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-derived-autoemit",
    title: NonEmptyStr::new("Порождённые файлы перепорождаются коммитом"),
    slice: crate::slice::s_one_commit_work,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_063),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "commit и work done перепорождают AGENTS.md, сайт, снимок рабочего пространства и проекции правил и включают изменённые в коммит; пол атак поднимается до числа прошедших; калитка по-прежнему сверяет свежесть; тест на устаревший снимок, исправленный коммитом."
    ),
);
