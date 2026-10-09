use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-classification-const",
    specification: crate::rfc::rfc_2026_001,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "классификация сканом могла разойтись со статусом записи, вычисленным компилятором"
        ),
        tests: nonempty![crate::anchor::classification_const_enforced],
    }),
    statement: NonEmptyStr::new(
        "Классификация записи сканом сверяется со значением, вычисленным компилятором."
    ),
    rationale: "emit_derived порождает утверждения, сверяющие классификацию скана со значением, которое компилятор вычисляет из самой записи: расхождение — ошибка сборки реестра, а не находка валидатора. Обход опробован тестом classification-const-enforced.",
    enforced_by: &[crate::anchor::derived_classification],
    tests: &[crate::anchor::classification_const_enforced],
);
