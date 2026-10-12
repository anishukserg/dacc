use dacc_core::NonEmptyStr;

dacc_work::upgrade!("u-0-7-0-review-links",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("0.7.0"),
    subject: NonEmptyStr::new("dacc_knowledge::Review has two new required fields, work: WorkRef (the work reviewed) and reviewer: Reviewer (Profile(AdmissionRef) for a reader with an admission profile, Outside { name } for one without; an outside review is not counted as independent by landing), and its field findings changes type from NonEmpty<NonEmptyStr> to &[Finding], where Finding is { text: NonEmptyStr, state: FindingState } and FindingState is Open or Resolved { note: NonEmptyStr }; dacc_knowledge gains Finding, FindingState, Reviewer, ReviewLink and Review::has_open_findings, the scan generates the REVIEW_LINKS table (one dacc_knowledge::ReviewLink row per review record), and dacc and dacc_knowledge re-export the new names"),
    how: NonEmptyStr::new(
        "in every review! record add `work: crate::work::w_<slug>,` (the work the reading belongs to) and `reviewer: Reviewer::Profile(crate::admission::a_<slug>),` (the admission profile of the reader; it must exist under doc/admission) or `reviewer: Reviewer::Outside { name: NonEmptyStr::new(\"name\") }` for a reader without a profile, never a profile the reader did not hold, and replace `findings: nonempty_str![\"text\", ...]` with `findings: &[Finding { text: NonEmptyStr::new(\"text\"), state: FindingState::Resolved { note: NonEmptyStr::new(\"how it was resolved\") } }, ...]`, using `state: FindingState::Open` for a finding still open (add `use dacc_knowledge::{Finding, FindingState, Reviewer};` to the record); a clean review has `findings: &[]`; the free-text `authors` field is kept; a review of a missing work or by an unknown profile does not compile; compiled code finds the reviews of a work in REVIEW_LINKS (rows with work, reviewer: Option<AdmissionRef> (None for Outside) and has_open_findings)"
    ),
);
