use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-journal-race",
    title: NonEmptyStr::new("Гонка журнала: commit и work done без журнального замка, безусловный откат события"),
    slice: crate::slice::s_1_2_0_journal_race,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("параллельный процесс получает отказ с кодом причины, а не теряет событие") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("cargo dacc commit и work done берут журнальный замок до замка коммита — порядок тот же, что у record_and_commit*, внутренний вход из work_journal не берёт замок повторно; перепорождение commit не подбирает чужую запись журнала. Откат record_and_commit* при отказе коммита не трогает файл, если событие уже в HEAD или файл изменён не этой командой. Тест, красный до правки: regen_command — долгий скрипт, commit в фоне, затем work drop; после обоих событие ровно в одном коммите с сообщением drop, журнал в рабочем дереве равен HEAD. Модульный тест отката: событие в HEAD и nothing-to-commit — файл остаётся равен HEAD."),
);
