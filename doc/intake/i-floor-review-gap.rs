use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-floor-review-gap",
    title: NonEmptyStr::new("work done поднимает точный пол атак в dacc.toml после снимка, а привязка проверки dacc.toml не прощает: работа с новыми атаками получает review-stale на собственном приземлении"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Ревью w-intake-outcomes (a-claude-opus, 2026-10-19)"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 10, 19),
    due: date!(2026, 11, 15),
    outcome: IntakeOutcome::BecameWork(crate::work::w_floor_review_binding),
);
