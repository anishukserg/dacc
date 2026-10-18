use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-metrics-window",
    title: NonEmptyStr::new("metrics считает по всей истории: окно --since нужно, чтобы видеть, снизил ли work done долю служебных коммитов"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Ревью w-flow-metrics (a-claude-opus, 2026-10-18)"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 10, 18),
    due: date!(2026, 11, 15),
    outcome: IntakeOutcome::BecameWork(crate::work::w_metrics_window),
);
