use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-history-evidence",
    title: NonEmptyStr::new("Приземление с evidence = history, записанное в журнал руками для работы без событий, проходит всю калитку: условия восстановления из истории не сужены"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Ревью w-gate-landing-recheck (a-claude-opus, 2026-10-18)"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 10, 18),
    due: date!(2026, 11, 15),
    outcome: IntakeOutcome::BecameWork(crate::work::w_history_evidence),
);
