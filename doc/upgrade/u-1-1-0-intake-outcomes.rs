use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-intake-outcomes",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("dacc_work::IntakeOutcome has two new variants, Answered { by: KnowledgeRef } and Noted { reason }, and dacc_work gains KnowledgeRef (Adr(AdrRef) | Rfc(RfcRef) | Invariant(InvariantRef)): an intake is answered by a decision, a specification or an invariant, and an observation that needs no action is noted; both are closed outcomes"),
    how: NonEmptyStr::new(
        "no action beyond the `_` arm that u-1-1-0-record-form asks for every match on IntakeOutcome: it gains Answered { by: KnowledgeRef } and Noted { reason }, and dacc_work gains KnowledgeRef (Adr | Rfc | Invariant). To use them: an intake that a decision, a specification or an invariant answers closes as IntakeOutcome::Answered { by: KnowledgeRef::Adr(crate::adr::adr_...) } (with use dacc_work::KnowledgeRef; Rfc and Invariant likewise) instead of Rejected with the answer in the text; DecidedBy stays; keep Rejected for what was refused. An observation that needs no action closes as IntakeOutcome::Noted { reason: NonEmptyStr::new(\"...\") }, only for IntakeKind::Observation (any other kind does not compile, E0080). Both are closed outcomes: the gate, status and the loosening knob treat them as not open; the due date stays mandatory (intake-expired); see adr-2026-069"
    );
    action: UpgradeAction::None,
);
