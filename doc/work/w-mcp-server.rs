use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-mcp-server",
    title: NonEmptyStr::new("Подкоманда mcp: ручной stdio JSON-RPC сервер"),
    slice: crate::slice::s_agent_mcp,
    origin: WorkOrigin::Request(crate::intake::i_agent_channel),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("cargo dacc mcp обслуживает newline-delimited JSON-RPC 2.0 поверх stdio — initialize, tools/list, tools/call и notifications — собственным разбором без новых зависимостей; снимок реестра собирается при старте и пересобирается по хэшу журнала и снимку исходников членов; расходящийся снимок ответа не даёт; сервер и калитка — один бинарник."),
);
