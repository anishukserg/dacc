use dacc_core::NonEmptyStr;

dacc_work::upgrade!("u-0-6-0-discharge-predicate",
    from: NonEmptyStr::new("0.5.2"),
    to: NonEmptyStr::new("0.6.0"),
    subject: NonEmptyStr::new("the obligation discharge condition is a typed predicate"),
    how: NonEmptyStr::new(
        "rename the discharged_when field of every obligation! record to discharge: Discharge::ByObligation, ByDecision(AdrRef) or BySpecification(RfcRef)"
    ),
);