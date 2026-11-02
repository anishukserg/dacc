use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-frozen-outside",
    title: NonEmptyStr::new("Чтение постороннего"),
    angle: NonEmptyStr::new("Чтение без профиля допуска и без названного коммита."),
    work: crate::work::w_frozen_spec,
    reviewer: Reviewer::Outside {
        name: NonEmptyStr::new("Посторонний"),
    },
    reviewed: Reviewed::Unbound,
    findings: &[
        Finding {
            text: NonEmptyStr::new("Находка открыта."),
            state: FindingState::Open,
        },
    ],
    authors: nonempty_str!["Посторонний", "Ещё один читатель"],
    decided_at: dacc_core::date!(2026, 11, 2),
);
