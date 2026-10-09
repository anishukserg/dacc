use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-output-contract",
    title: NonEmptyStr::new("Строка вердикта, причина, fix и next у всех команд"),
    slice: crate::slice::s_agent_output,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_064),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Общий формат конца вывода: причина и выдержка журнала перед строкой вердикта, fix: и next: где применимо; журналы шагов калитки — в файлы с названным путём, подробный вывод по --verbose; тест контракта на commit, work, slice, gate, emit."
    ),
);
