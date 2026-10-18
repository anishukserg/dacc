use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-metrics-window",
    title: NonEmptyStr::new("Окно метрик --since"),
    slice: crate::slice::s_intake_followups,
    origin: WorkOrigin::Request(crate::intake::i_metrics_window),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("cargo dacc metrics --since <rev|date> считает метрики потока только по окну; детерминировано; тест."),
);
