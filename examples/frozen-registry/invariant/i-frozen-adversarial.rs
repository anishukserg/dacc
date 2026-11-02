use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-frozen-adversarial",
    specification: crate::rfc::rfc_2026_001,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new("Обход опробован атакой."),
        tests: nonempty![crate::anchor::frozen_attack],
    }),
    statement: NonEmptyStr::new("Обход опробован атакующим тестом."),
    rationale: "Атака и контроль названы.",
    enforced_by: &[crate::anchor::frozen_attack],
    tests: &[crate::anchor::frozen_attack, crate::anchor::frozen_control],
);
