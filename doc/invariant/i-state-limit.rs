use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-state-limit",
    specification: crate::rfc::rfc_2026_003,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "ответ state мог расти вместе с реестром и превышать потолок незаметно"
        ),
        tests: nonempty![crate::anchor::state_cap_enforced],
    }),
    statement: NonEmptyStr::new(
        "Ответ state не превышает 2 КБ и содержит только изменяющееся за день."
    ),
    rationale: "STATE_LIMIT — константа потолка ответа state, а сам ответ несёт свёртку дня — события дня и открытую работу, а не полный реестр. Обход опробован тестом state-cap-enforced: восемьдесят записанных работ не раздувают ответ длинее 2 КБ, усечение названо явно.",
    enforced_by: &[crate::anchor::state_limit, crate::anchor::explicit_truncation],
    tests: &[crate::anchor::state_cap_enforced],
);
