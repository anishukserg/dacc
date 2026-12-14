use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-push-check",
    title: NonEmptyStr::new("Проверка до push: команда пишет вердикты по sha, хук pre-push на sh и git без сборки и сети"),
    slice: crate::slice::s_1_2_0_no_ci,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_083),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("cargo dacc push-check по диапазону от удалённой ветки проверяет сообщения коммитов, приземления журнала, внешние имена в истории и cargo-deny по свежей базе на вершине и пишет вердикт по sha и версии инструмента в .git/; повторный запуск проверяет только коммиты без вердикта текущей версии; других писателей вердиктов нет; .githooks/pre-push — sh и git без cargo и сети: ветка archive — отказ, коммит без вердикта текущей версии — мгновенный отказ с названием команды; тесты: хук с вердиктами проходит, без вердикта отказывает, вердикт другой версии не засчитан, push-check находит коммит без основания, подделанное приземление, внешнее имя в истории."),
);
