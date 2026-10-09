use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-ci-hardening",
    title: NonEmptyStr::new("CI независим от проверяемой калитки и не глушит сбои"),
    slice: crate::slice::s_gate_and_ci,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_ci_self_judging,
    },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "gate.yml исполняет fmt, clippy и test отдельными шагами помимо калитки; mutation.yml читает outcomes.json без глушения сбоев, право записи только у шага публикации, учётные данные не сохраняются; версии cargo-mutants и cargo-llvm-cov закреплены; загрузчик покрытия сверяется по контрольной сумме."
    ),
);
