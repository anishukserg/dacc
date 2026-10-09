use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-anchor-errors",
    specification: crate::rfc::rfc_2026_001,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "опечатка в ключе, режиме или id разметки могла молча снять разметку"
        ),
        tests: nonempty![crate::anchor::markup_error_rejected_enforced],
    }),
    statement: NonEmptyStr::new(
        "Ошибка в записи разметки отвергается на месте, а не превращается молча в отсутствие разметки."
    ),
    rationale: "Разбор разметки отвергает неизвестный ключ, неизвестный режим и id, который нельзя сделать константой, называя строку атрибута: молчаливого исчезновения разметки нет ни на скане, ни при компиляции. Обход опробован тестом markup-error-rejected-enforced: опечатка в ключе отвергается с именем причины.",
    enforced_by: &[crate::anchor::markup_errors_rejected],
    tests: &[crate::anchor::markup_error_rejected_enforced],
);
