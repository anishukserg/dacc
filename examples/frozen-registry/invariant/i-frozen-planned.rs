use dacc_core::NonEmptyStr;
use dacc_knowledge::InvariantStatus;

dacc_knowledge::invariant!("i-frozen-planned",
    specification: crate::rfc::rfc_2026_001,
    status: InvariantStatus::Planned,
    statement: NonEmptyStr::new("Решено, не построено."),
    rationale: "Кода, тестов и обхода нет.",
    enforced_by: &[],
    tests: &[],
);
