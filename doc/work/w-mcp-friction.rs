use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-mcp-friction",
    title: NonEmptyStr::new("Счётчик трения машинного канала"),
    slice: crate::slice::s_agent_measure,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_004),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Сервер канала считает вызовы инструментов, объём ответов и повторные запросы после отказа; итог счётчика выводится командой CLI и не требует самооценки агента — трение выводится из поведения канала."),
);
