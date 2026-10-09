use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-legitimate-refusal",
    specification: crate::rfc::rfc_2026_003,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "отказ мог отвечаться той же формой, что сбой, — парсер агента не отличал бы законное от ошибочного"
        ),
        tests: nonempty![crate::anchor::legitimate_refusal_enforced],
    }),
    statement: NonEmptyStr::new(
        "Законный отказ отличается от сбоя полем legitimate."
    ),
    rationale: "Законный отказ отвечает json с legitimate: true (finish_json), сбой — с legitimate: false (error_json), и паника внутреннего нарушения в режиме json печатает ту же форму (работа w-legitimate-failure): у машинного контракта есть обе стороны поля. Обход опробован тестом legitimate-refusal-enforced: отказ show по несуществующей записи несёт legitimate: true и код причины, и парсер отличает его от сбоя.",
    enforced_by: &[crate::anchor::legitimate_refusal, crate::anchor::failure_field],
    tests: &[crate::anchor::legitimate_refusal_enforced],
);
