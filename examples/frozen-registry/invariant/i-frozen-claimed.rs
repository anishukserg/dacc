use dacc_core::NonEmptyStr;
use dacc_knowledge::InvariantStatus;

dacc_knowledge::invariant!("i-frozen-claimed",
    specification: crate::rfc::rfc_2026_001,
    status: InvariantStatus::Claimed {
        bypass: NonEmptyStr::new("Обход описан, но не опробован."),
    },
    statement: NonEmptyStr::new("Код и тесты есть."),
    rationale: "Тесты названы, обход не опробован.",
    enforced_by: &[crate::anchor::frozen_attack],
    tests: &[crate::anchor::frozen_control],
);
