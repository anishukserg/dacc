use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-land-independence",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("work land and work done require an independent review by radius: for a work whose radius is above local the tree before the landing commit must hold a review! of the work whose Reviewer::Profile satisfies the kind of independence of the radius against the author and the landing executor, and no review of the work may hold an open finding; the started event gains an optional field executor (the author of the work, written by work next and by the landing of an unstarted work), the fold exposes it (Journal::started_by); dacc_journal::Kind::Started is no longer a unit variant but Kind::Started { executor: Option<String> }; the refusal codes review-missing, review-not-independent and review-open-findings are new; the level requirement l4-review-independence is checked instead of refusing"),
    how: NonEmptyStr::new(
        "radius → kind: crate needs a different identity (another human, or another agent name/model pair), contract a different model, persistent a different vendor (the first segment of the model name), irreversible two different humans (reviewer and landing executor); local needs no review; a Reviewer::Outside never counts; before a work above local lands, record doc/review/<v-slug>.rs with work: crate::work::<w_slug> and reviewer: Reviewer::Profile(crate::admission::<a_slug>) in a commit before the landing one (a review added in the landing commit itself does not count), and resolve its findings (FindingState::Resolved); a work started by an earlier tool has a started event without executor, its author is unknown and the comparison with the author is refused — plan the work again or land it from a later work; in code that builds or matches journal events replace Kind::Started by Kind::Started { executor: None } (or a profile) in constructors and by Kind::Started { .. } in patterns; the gate accepts a started event without executor and requires a named one to have an admission record in the tree before the commit (journal-executor-unknown); to declare L4 a project needs at least two admission profiles with distinct identities and one review! linking a work with a recorded profile as reviewer"
    );
    action: UpgradeAction::Required,
);
