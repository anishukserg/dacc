use dacc_core::NonEmptyStr;
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-frozen-unrepresentable",
    specification: crate::rfc::rfc_2026_001,
    status: InvariantStatus::Enforced(Enforced::Unrepresentable),
    statement: NonEmptyStr::new("Нарушение невыразимо типами."),
    rationale: "Типы не дают записать нарушение.",
    enforced_by: &[crate::anchor::frozen_attack],
    tests: &[],
);
