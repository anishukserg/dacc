use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-mcp-directives",
    title: NonEmptyStr::new("Директивы агентов называют машинный канал"),
    slice: crate::slice::s_agent_mcp,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_072),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("cargo dacc emit all называет машинный канал рядом с командами CLI: где MCP настроен, директива ведёт агента к инструментам канала, где нет — к командам с --format json; повторная генерация идентична закоммиченной — это сверяет тест."),
);
