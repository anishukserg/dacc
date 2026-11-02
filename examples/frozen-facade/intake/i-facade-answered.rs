use dacc::{date, IntakeKind, IntakeOutcome, KnowledgeRef, NonEmptyStr};

dacc::intake!("i-facade-answered",
    title: NonEmptyStr::new("Вопрос, отвеченный решением образца фасада"),
    kind: IntakeKind::Question,
    source: NonEmptyStr::new("Образец"),
    owner: crate::admission::a_facade_agent,
    opened: date!(2026, 10, 1),
    due: date!(2099, 1, 1),
    outcome: IntakeOutcome::Answered { by: KnowledgeRef::Adr(crate::adr::adr_2026_001) },
);
