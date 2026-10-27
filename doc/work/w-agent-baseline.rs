use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-agent-baseline",
    title: NonEmptyStr::new("Базовая линия токенов агента воспроизводима из дерева"),
    slice: crate::slice::s_agent_measure,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_004),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Анализатор журналов сессий Qwen Code и Claude Code лежит в дереве проекта и запускается одной командой: по каталогам журналов он отвечает числами промптов, вызовов, токенов и байтов результатов по категориям навигации, канала dacc и диагностики; числа базовой линии трёх проектов (2026-10-27, записаны в контексте решений 71 и 72) воспроизводятся этим прогоном, а не собираются руками."),
);
