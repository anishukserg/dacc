use dacc_core::NonEmptyStr;
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-admission-identity",
    specification: crate::rfc::rfc_2026_003,
    status: InvariantStatus::Enforced(Enforced::Unrepresentable),
    statement: NonEmptyStr::new(
        "Идентичность исполнителя несёт род и модель одной конструкцией: агент без названной модели и человек с моделью невыразимы."
    ),
    rationale: "Identity::Agent несёт model внутри варианта, а у Identity::Human поля модели нет: род путать нечего, и модель агента — его собственные слова, а не пропуск в записи. Атака и контроль — в документации типа (compile_fail,E0063 и собирающийся контроль), профиль допуска собирается только полным составом идентичности и трёх прав.",
    enforced_by: &[crate::anchor::admission_identity],
    tests: &[crate::anchor::admission_identity_enforced],
);
