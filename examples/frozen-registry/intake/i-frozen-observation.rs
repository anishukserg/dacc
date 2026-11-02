use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-frozen-observation",
    title: NonEmptyStr::new("Принятое к сведению наблюдение"),
    kind: IntakeKind::Observation,
    source: NonEmptyStr::new("Образец"),
    owner: crate::admission::a_frozen_human,
    opened: date!(2026, 10, 1),
    due: date!(2099, 1, 1),
    outcome: IntakeOutcome::Noted { reason: NonEmptyStr::new("Действий не требует.") },
);
