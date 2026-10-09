use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-explicit-truncation",
    specification: crate::rfc::rfc_2026_003,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "усечение могло происходить молча — без строки truncated и полей shown/total"
        ),
        tests: nonempty![crate::anchor::truncation_explicit_enforced],
    }),
    statement: NonEmptyStr::new(
        "Усечение вывода обязано быть явным: молчаливое усечение запрещено."
    ),
    rationale: "cap_text дописывает строку «truncated: N of M lines», а машинные ответы несут поля truncated, shown и total: усечённый ответ обязан назвать усечение и его меру. Обход опробован тестом truncation-explicit-enforced: усечённый json остаётся валидным, объявляет truncated: true и называет shown/total.",
    enforced_by: &[crate::anchor::explicit_truncation],
    tests: &[crate::anchor::truncation_explicit_enforced],
);
