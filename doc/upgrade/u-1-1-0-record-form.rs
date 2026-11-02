use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-record-form",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("the form of the records is frozen from 1.1: the required fields of a record macro stay the same within 1.x, a new field arrives as an optional one in a section after a semicolon, and the frozen sample examples/frozen-registry, built in every gate run, holds records of every kind in this form"),
    how: NonEmptyStr::new(
        "only Rust code outside the registry needs edits, your records build as before: a match on an enum of a record gets a `_` arm (Level, Identity, Discharge, InquiryOutcome, DebtDischarge, RulesEntry, IntakeKind, IntakeOutcome, KnowledgeRef, Breaking, InvariantStatus, Enforced, Reviewer, Reviewed, FindingState, BlastRadius, dacc_rules::Measure; WorkOrigin and DocStatus stay exhaustive), and a record built by a struct literal instead of its macro gets `optional: <Name>Optional::NONE` (Thrust, Slice, WorkItem, Obligation, Limitation, Upgrade, Conformance, AdmissionProfile, Component, ArchitectureDecision, DomainSpecification, Invariant, Review)"
    );
    action: UpgradeAction::Required,
);
