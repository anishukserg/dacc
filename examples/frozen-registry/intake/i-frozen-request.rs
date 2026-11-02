use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-frozen-request",
    title: NonEmptyStr::new("Заявка, ставшая работой"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Образец"),
    owner: crate::admission::a_frozen_human,
    opened: date!(2026, 10, 1),
    due: date!(2099, 1, 1),
    outcome: IntakeOutcome::BecameWork(crate::work::w_frozen_request),
);
