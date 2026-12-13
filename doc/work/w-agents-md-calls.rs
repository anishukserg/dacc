use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-agents-md-calls",
    title: NonEmptyStr::new("AGENTS.md без призывов без исполнителя: навигация через find/grep/ls и cargo через tail/grep"),
    slice: crate::slice::s_agent_harness,
    origin: WorkOrigin::Toil { justification: NonEmptyStr::new("бриф владельца 2026-12-13 по решениям портфеля D-006 и D-007: обвязка агента вне кода продукта, без архитектурного следа; снятие двух строк прозы из текста генератора по правилу D-007.9 «призыв без исполнителя удаляется»: команды, их ответы и шаг directives не меняются") },
    taxon: taxon!(Subsystem, Access),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Генератор директивы (access::directives) больше не пишет двух призывов, которые ничто не исполняет: «Do not navigate the registry with find, grep or ls; ripgrep is allowed for sources only» и «do not run cargo through tail and grep, and run tests through nextest where the project uses it». Описание команд ls/show/refs/find и run остаётся справкой; AGENTS.md перепорождён cargo dacc emit all, шаг гейта directives его принимает."),
);
