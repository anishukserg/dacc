use dacc_core::NonEmptyStr;

dacc_work::upgrade!("u-0-6-0-discharge-predicate",
    from: NonEmptyStr::new("0.5.2"),
    to: NonEmptyStr::new("0.6.0"),
    subject: NonEmptyStr::new("the obligation discharge condition is a typed predicate"),
    how: NonEmptyStr::new(
        "rename the discharged_when field of every obligation! record to discharge: Discharge::ByObligation, ByDecision(AdrRef) or BySpecification(RfcRef); a norm without an executor is an obligation! record plus a work with origin WorkOrigin::Obligation(crate::obligation::o_slug) in the plan: since 0.6.0 a PLANNED work (no journal events) discharges the obligation, a landed one is not required, only a dropped one stops counting; so the hand-kept list of promises without an executor becomes doc/obligation/o-<slug>.rs (title, discharge: Discharge::ByObligation, criteria: nonempty![NonEmptyStr::new(...)]) and doc/work/w-<slug>.rs; the registry does not build while an obligation has no such work, and the directory doc/obligation must exist"
    ),
);