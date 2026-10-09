use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-json-everywhere",
    title: NonEmptyStr::new("Машинный формат у изменяющих команд"),
    slice: crate::slice::s_agent_output,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_064),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "--format json у commit, work, slice, journal, gate и emit с полями verdict, code, reason, fix, next, changed; help --format json объявляет все команды с аргументами, стоимостью и мутированием; тест контракта."
    ),
);
