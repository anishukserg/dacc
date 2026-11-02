use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-frozen-question",
    title: NonEmptyStr::new("Вопрос, решённый решением"),
    kind: IntakeKind::Question,
    source: NonEmptyStr::new("Образец"),
    owner: crate::admission::a_frozen_human,
    opened: date!(2026, 10, 1),
    due: date!(2099, 1, 1),
    outcome: IntakeOutcome::DecidedBy(crate::adr::adr_2026_001),
);
