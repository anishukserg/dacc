use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-nextest-harness-silent",
    title: NonEmptyStr::new("Цель harness = false, молча отвечающая на --list, не даёт зелёного шага тестов"),
    slice: crate::slice::s_gate_speed,
    origin: WorkOrigin::Divergence { specification: crate::rfc::rfc_2026_004, limitation: crate::limitation::l_nextest_harness_silent },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Калитка не выдаёт зелёный шаг тестов за цель с собственным main, которую nextest не запустил: цель либо запускается как тест, либо шаг отказывает громко и называет цель; ограничение l-nextest-harness-silent снято или заменено решением с названной границей."),
);
