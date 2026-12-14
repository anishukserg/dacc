use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-cycles",
    title: NonEmptyStr::new("Циклы модулей: шаг гейта на rustqual 1.8.3 по модулям крейтов"),
    slice: crate::slice::s_1_2_0_gate_steps,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Шаг гейта запускает rustqual 1.8.3 (версия сверяется) по модулям крейтов, не из корня; база — модули в циклах (6 циклов, около 52 строк), ключ — крейт и модуль, описание — состав цикла: модуль, вошедший в цикл, — отказ, вышедший — база сокращается; в сдаче описано, как шаг запускает rustqual"),
);
