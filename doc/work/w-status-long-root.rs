use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-status-long-root",
    title: NonEmptyStr::new("Захват другой рабочей копии называет владельца при длинном пути"),
    slice: crate::slice::s_project_start,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_003, violated: NonEmptyStr::new("cargo dacc status называет владельца захвата другой рабочей копии; строка обрезается по 160 знакам, и при корне длиннее примерно 90 знаков имя владельца теряется, а тест a_claim_of_another_worktree_names_its_owner и с ним полный ярус калитки падают.") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("cargo dacc status называет владельца захвата полным путём к дереву, пока путь умещается в бюджет ответа (около 1,4 КБ; длиннее захват уходит в «and N more», и ответ не растёт), тест держит это на корне длиннее 160 знаков, и полный ярус калитки проходит в таком дереве."),
);
