use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-live-references",
    specification: crate::rfc::rfc_2026_001,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "сослаться на документ текстом или конструктором вместо пути к константе"
        ),
        tests: nonempty![crate::anchor::attack_reference_deleted],
    }),
    statement: NonEmptyStr::new("Ссылка на несуществующий документ не компилируется."),
    rationale: "Ссылка — путь к константе, которую скан порождает из имени документа: удалённый документ уносит константу, и ссылка на него перестаёт собираться. Обход опробован атакой attack-reference-deleted (E0425) с позитивным контролем control-reference-live.",
    enforced_by: &[crate::anchor::reference_constants],
    tests: &[
        crate::anchor::attack_reference_deleted,
        crate::anchor::control_reference_live,
    ],
);
