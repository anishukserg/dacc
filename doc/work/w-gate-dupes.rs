use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-dupes",
    title: NonEmptyStr::new("Дубли: шаг гейта на cargo-dupes 0.2.1 с адаптером и базой"),
    slice: crate::slice::s_1_2_0_gate_steps,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Шаг гейта запускает cargo-dupes 0.2.1 (версия сверяется) и адаптер: точные группы, тела текстом без пробелов, комментариев и сигнатуры, не короче 5 строк; ключ — fingerprint, файл и имя; «Failed to parse» — отказ; прочие группы — в ночной отчёт; база содержит около 40 групп в тестах и is_finished; место адаптера названо в сдаче как предложение. По решению владельца D-010 от 2026-12-14 в этой работе убраны две копии в рабочем коде, которые находит find-dup-defs, а текстовый критерий cargo-dupes пропускает: перечисление Kind с одинаковым match — crates/dacc-cli/src/workspace.rs:64 (name) и crates/dacc-scan/src/workspace.rs:89 (shown), одно понятие в двух крейтах; anchors_in — crates/dacc-cli/src/access/place.rs:161 и crates/dacc-cli/src/access/report.rs:169, правленая копия разбора. Готово, когда копий нет, а публичный API не сломан: общий тип или функция вводятся добавлением, без удаления"),
);
