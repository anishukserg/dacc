use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-superseded-position",
    specification: crate::rfc::rfc_2026_001,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "поставить AdrRef живого решения в позицию «замещённое»"
        ),
        tests: nonempty![crate::anchor::attack_retirement_live_ref],
    }),
    statement: NonEmptyStr::new(
        "Ссылка на живое решение из позиции «замещённое» не компилируется."
    ),
    rationale: "Модуль superseded порождает константы SupersededRef только для замещённых записей, а позиция «замещённое» принимает только этот тип: подставить ссылку живого решения нечем. Обход опробован атакой attack-retirement-live-ref (E0308) с контролем control-retirement-superseded-ref и тестом superseded-module-enforced.",
    enforced_by: &[crate::anchor::reference_constants],
    tests: &[
        crate::anchor::attack_retirement_live_ref,
        crate::anchor::superseded_module_enforced,
    ],
);
