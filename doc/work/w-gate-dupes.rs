use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-dupes",
    title: NonEmptyStr::new("Дубли: шаг гейта на cargo-dupes 0.2.1 с адаптером и базой"),
    slice: crate::slice::s_1_2_0_gate_steps,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Шаг гейта запускает cargo-dupes 0.2.1 (версия сверяется) и адаптер: точные группы, тела текстом без пробелов, комментариев и сигнатуры, не короче 5 строк; ключ — fingerprint, файл и имя; «Failed to parse» — отказ; прочие группы — в ночной отчёт; база содержит около 40 групп в тестах и is_finished; место адаптера названо в сдаче как предложение"),
);
