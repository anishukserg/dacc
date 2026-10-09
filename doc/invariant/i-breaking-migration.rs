use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-breaking-migration",
    specification: crate::rfc::rfc_2026_001,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "отметить решение ломающим и не приложить шаги миграции"
        ),
        tests: nonempty![crate::anchor::attack_breaking_without_migration],
    }),
    statement: NonEmptyStr::new("Ломающее решение без инструкций миграции невыразимо."),
    rationale: "Breaking::Yes несёт migration внутри варианта: пары «ломающее: да» и «шаги: …» нет, согласовывать нечего, и каждый шаг непуст по типу. Обход опробован атакой attack-breaking-without-migration (E0063 — нет поля migration) с позитивным контролем control-breaking-with-migration.",
    enforced_by: &[crate::anchor::breaking_migration],
    tests: &[
        crate::anchor::attack_breaking_without_migration,
        crate::anchor::control_breaking_with_migration,
    ],
);
