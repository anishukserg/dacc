use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-mutants-in-diff",
    title: NonEmptyStr::new("Мутации по строкам работы шагом яруса land или ночью по дифу дня"),
    slice: crate::slice::s_1_2_0_test_speed,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_084),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Мутации по строкам работы (--in-diff) шагом яруса land, если замер после ускорений покажет приемлемое время; иначе — ночью по дифу дня. Решение и замер — в сдаче."),
);
