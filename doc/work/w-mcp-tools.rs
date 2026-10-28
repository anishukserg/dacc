use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-mcp-tools",
    title: NonEmptyStr::new("Инструменты MCP: навигация слоя доступа и digest"),
    slice: crate::slice::s_agent_mcp,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_072),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("tools/list объявляет только читающие инструменты — map, where, ls, show, refs, find, brief, state и digest (решение 71) — с описаниями из help --format json: назначение, стоимость, мутирование; ответ tools/call равен --format json одноимённой команды и не превышает её бюджета; мутирующие команды инструментами не открываются."),
);
