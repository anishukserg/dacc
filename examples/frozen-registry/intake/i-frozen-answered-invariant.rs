use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome, KnowledgeRef};

dacc_work::intake!("i-frozen-answered-invariant",
    title: NonEmptyStr::new("Вопрос, отвеченный инвариантом"),
    kind: IntakeKind::Question,
    source: NonEmptyStr::new("Образец"),
    owner: crate::admission::a_frozen_human,
    opened: date!(2026, 10, 1),
    due: date!(2099, 1, 1),
    outcome: IntakeOutcome::Answered { by: KnowledgeRef::Invariant(crate::invariant::i_frozen_planned) },
);
