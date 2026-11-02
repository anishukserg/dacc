use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome, KnowledgeRef};

dacc_work::intake!("i-frozen-answered-adr",
    title: NonEmptyStr::new("Вопрос, отвеченный решением"),
    kind: IntakeKind::Question,
    source: NonEmptyStr::new("Образец"),
    owner: crate::admission::a_frozen_human,
    opened: date!(2026, 10, 1),
    due: date!(2099, 1, 1),
    outcome: IntakeOutcome::Answered { by: KnowledgeRef::Adr(crate::adr::adr_2026_003) },
);
