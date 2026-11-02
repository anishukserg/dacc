use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-frozen-rejected",
    title: NonEmptyStr::new("Отклонённая заявка"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Образец"),
    owner: crate::admission::a_frozen_human,
    opened: date!(2026, 10, 1),
    due: date!(2099, 1, 1),
    outcome: IntakeOutcome::Rejected { reason: NonEmptyStr::new("Вне охвата.") },
);
