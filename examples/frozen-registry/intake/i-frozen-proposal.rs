use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-frozen-proposal",
    title: NonEmptyStr::new("Предложение с текстом"),
    kind: IntakeKind::Proposal,
    source: NonEmptyStr::new("Образец"),
    owner: crate::admission::a_frozen_human,
    opened: date!(2026, 10, 1),
    due: date!(2099, 1, 1),
    outcome: IntakeOutcome::Open,
    text: include_str!("i-frozen-proposal.md"),
);
