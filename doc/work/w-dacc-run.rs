use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-dacc-run",
    title: NonEmptyStr::new("Команда run: запуск cargo с журналом и digest"),
    slice: crate::slice::s_agent_run,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_073),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("cargo dacc run <test|clippy|check|build|doc> [аргументы cargo] запускает cargo без оболочки с --message-format=json, пишет полный журнал в каталог dacc-run внутри каталога сборки, печатает digest тем же кодом, что и отказ калитки, и путь к журналу, и возвращает 0 при успехе, 1 при провале cargo и 2 при отказе запуска; другой глагол, --config, -Z и свой --message-format отказывают с кодом; команда работает в любом cargo-дереве без реестра и не пишет в реестр и журнал; AGENTS.md называет её вместо запуска cargo с фильтрами вывода; запись invariant! держит закрытый список глаголов и полный журнал анкерами кода и теста."),
);
