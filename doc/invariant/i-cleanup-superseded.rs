use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-cleanup-superseded",
    specification: crate::rfc::rfc_2026_002,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "подменить SupersededRef на AdrRef — уборка уехала бы на живое решение"
        ),
        tests: nonempty![crate::anchor::attack_retirement_live_ref],
    }),
    statement: NonEmptyStr::new("Уборка ссылается только на замещённое решение."),
    rationale: "WorkOrigin::Retirement принимает только SupersededRef — отдельный тип ссылки на замещённое решение, константы которого скан порождает лишь для замещённых записей: подставить ссылку живого решения нечем. Обход опробован атакой attack-retirement-live-ref (E0308) с позитивным контролем control-retirement-superseded-ref.",
    enforced_by: &[crate::anchor::work_origin],
    tests: &[
        crate::anchor::attack_retirement_live_ref,
        crate::anchor::control_retirement_superseded_ref,
    ],
);
