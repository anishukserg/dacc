use dacc::{nonempty, Enforced, InvariantStatus, NonEmptyStr};

dacc::invariant!("i-facade-adversarial",
    specification: crate::rfc::rfc_2026_001,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new("Обход опробован атакой."),
        tests: nonempty![crate::anchor::facade_attack],
    }),
    statement: NonEmptyStr::new("Порождённый код не называет крейтов слоёв прямо."),
    rationale: "Атака и контроль названы.",
    enforced_by: &[crate::anchor::facade_attack],
    tests: &[crate::anchor::facade_attack, crate::anchor::facade_control];
);
