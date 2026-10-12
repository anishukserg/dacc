use dacc_core::NonEmptyStr;

dacc_work::upgrade!("u-0-7-0-intake-record",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("0.7.0"),
    subject: NonEmptyStr::new("dacc_work::WorkOrigin has a new variant Request(IntakeRef): a work grown from an incoming request recorded with intake!; dacc_work gains the intake! record (kind, source, owner, opened, due, outcome, optional text), dacc_core gains IntakeRef, the scan reads doc/intake and generates the intake module and ALL_INTAKES, and dacc_core::date gains the const-comparable CalendarDate used for the intake dates"),
    how: NonEmptyStr::new(
        "add a wildcard or a Request arm to every exhaustive match on dacc_work::WorkOrigin; to track incoming requests, questions, observations and proposals, add intake! records under doc/intake (file i-<slug>.rs; owner is an admission profile; a Proposal needs text: include_str!(...); the due date is not before the opened date) and create the work from one with cargo dacc work new <w-slug> --origin request --intake <i-slug> instead of the Toil default; the intake outcome must be Open or BecameWork of that work while the work has the Request origin, and an intake with outcome BecameWork(w) requires w to have the Request origin on it, otherwise the registry does not compile; a Request work lands with an ordinary proof"
    ),
);
